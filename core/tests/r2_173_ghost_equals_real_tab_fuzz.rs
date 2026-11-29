// SPDX-License-Identifier: GPL-3.0-or-later
//! R2-173 "Tab chèn ĐÚNG chữ mờ đang thấy" ở MỌI phím — fuzz so `peek_completion` với Tab THẬT trên
//! bản sao engine + văn bản (chuỗi phím ngẫu nhiên có xu hướng đi theo chữ mờ, xen ranh giới /
//! Backspace / Tab / tự học trong phiên). Sau LOOP-4 đường không cache cũng thuần (không clone) nên vi
//! sai cache↔không-cache (`loop3_fuzz_audit.rs`) không còn đối chiếu được với Tab; test này là chân
//! lý (audit chéo LOOP-4, claude-opus-7e41b2d9). Chạy được cả trên bản trước LOOP-4 (cùng số đo).

use textvn_core::keymap::{vk, KeyEvent};
use textvn_core::{DiacriticStyle, Engine, EngineOptions, Method};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn down(c: char) -> KeyEvent {
    match c {
        ' ' => KeyEvent {
            vk: vk::SPACE,
            ch: ' ' as u32,
            key_down: true,
            ..Default::default()
        },
        '\t' => KeyEvent {
            vk: vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..Default::default()
        },
        '\n' => KeyEvent {
            vk: vk::RETURN,
            ch: '\n' as u32,
            key_down: true,
            ..Default::default()
        },
        '\u{8}' => KeyEvent {
            vk: vk::BACK,
            key_down: true,
            ..Default::default()
        },
        _ => KeyEvent::char_down(c),
    }
}

const SEEDS: &[&str] = &[
    "nghieejm thu",
    "khasch hafng",
    "technol",
    "develop",
    "tooi uw",
    "phats trieenr",
    "quys khasch",
    "custom",
    "khanhp",
    "toois uw hoas",
    "meeting",
    "baso casoo",
    "the",
    "vieejt nam",
    "hello wor",
];
const LETTERS: &[u8] = b"aaeeiioouuywdfrsxjnnghhtcmlkbpqv";

fn opts_variant(i: u64) -> EngineOptions {
    let mut o = EngineOptions {
        enabled: !i.is_multiple_of(3),
        suggest_vn_complete: true,
        auto_capitalize: i % 4 == 1,
        method: if i % 5 == 2 {
            Method::Vni
        } else {
            Method::Telex
        },
        diacritic_style: if i.is_multiple_of(2) {
            DiacriticStyle::New
        } else {
            DiacriticStyle::Old
        },
        ..Default::default()
    };
    if !i.is_multiple_of(2) {
        o.style_words = vec![
            ("khanhpham".into(), 10),
            ("nghiệm thu".into(), 12),
            ("quý khách hàng".into(), 15),
            ("tối ưu hóa".into(), 9),
            ("developer".into(), 8),
            ("technology roadmap".into(), 7),
        ];
    }
    o
}

/// Audit chéo LOOP-4 (claude-opus-7e41b2d9): R2-173 "chữ mờ == Tab chèn" ở MỌI phím — so
/// `peek_completion` (đường thuần không clone của LOOP-4) với Tab THẬT trên bản sao engine + văn bản.
#[test]
fn r2_173_chu_mo_bang_tab_that_o_moi_phim_fuzz() {
    let mut rng = Lcg(0x10_0b4_7a5);
    let mut checks = 0u64;
    let mut ghosts = 0u64;
    for case in 0..600u64 {
        let mut o = opts_variant(case);
        o.style_learning_enabled = case % 4 == 2;
        let mut e = Engine::new(o);
        let mut doc: Vec<char> = Vec::new();
        let mut log: Vec<String> = Vec::new();
        let seed = SEEDS[rng.below(SEEDS.len() as u64) as usize];
        let mut script: Vec<char> = seed.chars().collect();
        for step in 0..80 {
            let c = if !script.is_empty() {
                script.remove(0)
            } else {
                let r = rng.below(100);
                let ghost = e.peek_completion();
                match (r, ghost.and_then(|g| g.chars().next())) {
                    (0..=54, Some(g)) => g,
                    (55..=72, _) | (0..=54, None) => {
                        LETTERS[rng.below(LETTERS.len() as u64) as usize] as char
                    }
                    (73..=82, _) => ' ',
                    (83..=88, _) => '\u{8}',
                    (89..=94, _) => '\t',
                    (95..=96, _) => '\n',
                    _ => ',',
                }
            };
            log.push(format!("{c:?}"));
            let k = down(c);
            let out = e.key(&k);
            textvn_core::sim::apply(&mut doc, &out.action, &k);
            let mut up = k;
            up.key_down = false;
            let _ = e.key(&up);
            // Ground truth: Tab thật trên bản sao.
            let ghost = e.peek_completion();
            let mut probe = e.clone();
            let mut pdoc = doc.clone();
            let tab = down('\t');
            let tout = probe.key(&tab);
            textvn_core::sim::apply(&mut pdoc, &tout.action, &tab);
            let appended: Option<String> = if pdoc.len() > doc.len() && pdoc.starts_with(&doc) {
                Some(pdoc[doc.len()..].iter().collect())
            } else {
                None
            };
            checks += 1;
            if let Some(g) = &ghost {
                ghosts += 1;
                assert_eq!(
                    Some(g.clone()),
                    appended,
                    "case {case} step {step}: chữ mờ {g:?} nhưng Tab chèn {appended:?} (doc {:?}): {}",
                    doc.iter().collect::<String>(),
                    log.join(" ")
                );
            }
        }
    }
    assert!(
        checks > 40_000 && ghosts > 1_000,
        "checks {checks} ghosts {ghosts}"
    );
}
