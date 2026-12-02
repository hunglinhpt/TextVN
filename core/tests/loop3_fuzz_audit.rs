// SPDX-License-Identifier: GPL-3.0-or-later
//! Audit chéo LOOP-3 (claude-opus-7e41b2d9): fuzz vi sai `peek_completion` (cache + dịch O(1))
//! với `peek_completion_uncached` sau MỌI sự kiện, trên chuỗi phím ngẫu nhiên có xu hướng ĐI THEO
//! chữ mờ (đường shift), xen ranh giới/Backspace/Tab/key-up/reset, adapter có lúc KHÔNG gọi peek,
//! phím do adapter tự bơm (`is_injected`) và phím bổ trợ đơn (Shift/Ctrl nhấn trước chữ).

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

fn modifier(vkey: u32, key_down: bool) -> KeyEvent {
    KeyEvent {
        vk: vkey,
        key_down,
        ..Default::default()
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
    // RSI-3: từ MỚI (ngoài lexicon) gõ một lần rồi gõ lại tiền tố không có ứng viên tĩnh ⇒ mục
    // cá nhân count=1 (tầng yếu) là ứng viên thắng duy nhất — đi qua đường dịch O(1) của LOOP-3.
    "khanhpham khanhp",
    "zalopay zalop",
    "khanhpham zalopay khanhph",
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
        // RSI-3: tự học trong phiên ⇒ mục cá nhân count=1 (tầng yếu) xuất hiện và có thể thắng.
        style_learning_enabled: i % 4 == 2 || i % 8 == 7,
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

fn check(e: &Engine, log: &[String], what: &str, checks: &mut u64) {
    *checks += 1;
    let cached = e.peek_completion();
    assert_eq!(
        cached,
        e.peek_completion_uncached(),
        "{what}: {}",
        log.join(" ")
    );
}

/// `inj_pct`: % phím chữ gửi kèm `is_injected`; `mod_pct`: % phím chữ có Shift/Ctrl nhấn-nhả
/// bao quanh (modifier key-down đơn lẻ tới engine trước phím chữ).
fn fuzz(seed: u64, inj_pct: u64, mod_pct: u64) -> (u64, u64) {
    let mut rng = Lcg(seed);
    let mut checks = 0u64;
    let mut shifts = 0u64;
    for case in 0..800u64 {
        let mut e = Engine::new(opts_variant(case));
        let mut log: Vec<String> = Vec::new();
        let seed = SEEDS[rng.below(SEEDS.len() as u64) as usize];
        let mut script: Vec<char> = seed.chars().collect();
        for step in 0..90 {
            let c = if !script.is_empty() {
                script.remove(0)
            } else {
                // 55%: đi theo chữ mờ (đường shift); còn lại: phím ngẫu nhiên / ranh giới / sửa.
                let r = rng.below(100);
                let ghost = e.peek_completion_uncached();
                match (r, ghost.and_then(|g| g.chars().next())) {
                    (0..=54, Some(g)) => g,
                    (55..=69, _) | (0..=54, None) => {
                        LETTERS[rng.below(LETTERS.len() as u64) as usize] as char
                    }
                    (70..=77, _) => ' ',
                    (78..=83, _) => '\u{8}',
                    (84..=88, _) => '\t',
                    (89..=90, _) => '\n',
                    (91..=93, _) => ',',
                    (94..=95, _) => {
                        e.reset();
                        log.push("<reset>".into());
                        continue;
                    }
                    _ => char::from_u32('A' as u32 + rng.below(26) as u32).unwrap(),
                }
            };
            let what = |tag: &str| format!("case {case} step {step} {tag}");
            let held = if rng.below(100) < mod_pct {
                let m = if rng.below(2) == 0 {
                    vk::LSHIFT
                } else {
                    vk::CONTROL
                };
                log.push(format!("<mod {m:#x} down>"));
                let _ = e.key(&modifier(m, true));
                check(&e, &log, &what("sau modifier xuống"), &mut checks);
                Some(m)
            } else {
                None
            };
            let mut k = down(c);
            if held == Some(vk::CONTROL) {
                k.mods |= textvn_core::keymap::MOD_CTRL;
            }
            if rng.below(100) < inj_pct {
                k.is_injected = true;
                log.push(format!("{c:?}<inj>"));
            } else {
                log.push(format!("{c:?}"));
            }
            let _ = e.key(&k);
            if rng.below(4) != 0 {
                // adapter thường peek sau phím xuống; đôi khi KHÔNG (cache phải tự đúng).
                check(&e, &log, &what("sau phím xuống"), &mut checks);
            }
            let mut up = k;
            up.key_down = false;
            let _ = e.key(&up);
            check(&e, &log, &what("sau key-up"), &mut checks);
            if let Some(m) = held {
                let _ = e.key(&modifier(m, false));
                check(&e, &log, &what("sau modifier nhả"), &mut checks);
            }
        }
        shifts += e.ghost_cache_stats().shifts;
    }
    (checks, shifts)
}

#[test]
fn loop3_audit_fuzz_phim_thuong() {
    let (checks, shifts) = fuzz(0x5eed_1007, 0, 0);
    // PRED-1: ngưỡng tin cậy ẩn bớt chữ mờ nhiễu nên số lần shift ít hơn (~967 vs >1000).
    assert!(
        checks > 80_000 && shifts > 500,
        "checks {checks} shifts {shifts}"
    );
}

#[test]
fn e102_cache_khop_uncached_khi_phim_tu_bom_chot_vong_du_doan() {
    let (checks, shifts) = fuzz(0x5eed_2007, 6, 0);
    assert!(
        checks > 80_000 && shifts > 500,
        "checks {checks} shifts {shifts}"
    );
}

#[test]
fn e102_cache_khop_uncached_khi_modifier_chot_vong_du_doan() {
    let (checks, shifts) = fuzz(0x5eed_3007, 0, 10);
    assert!(
        checks > 80_000 && shifts > 500,
        "checks {checks} shifts {shifts}"
    );
}

#[test]
fn loop3_audit_fuzz_tron_ca_hai() {
    let (checks, shifts) = fuzz(0x5eed_4007, 5, 8);
    assert!(
        checks > 80_000 && shifts > 500,
        "checks {checks} shifts {shifts}"
    );
}

/// Quét thêm hạt giống (chạy tay: `cargo test --release --test loop3_fuzz_audit -- --ignored`).
#[test]
#[ignore]
fn loop3_audit_fuzz_nhieu_hat_giong() {
    for s in 0..12u64 {
        let _ = fuzz(0xA11D_0000 + s, 4, 8);
    }
}

/// RSI-3 × LOOP-3: mục cá nhân tầng YẾU (gõ một lần) là ứng viên thắng duy nhất khi tiền tố không có
/// ứng viên tĩnh — đi theo chữ mờ từng phím (đường dịch O(1)) phải luôn khớp `peek_completion_uncached`,
/// và Tab chèn đúng chữ mờ (R2-173).
#[test]
fn rsi3_tang_yeu_thang_khi_tinh_rong_va_dich_khop_uncached() {
    let mut shifts = 0u64;
    for enabled in [true, false] {
        for (learn, retype) in [("khanhpham ", "kha"), ("zalopay ", "zal")] {
            let mut e = Engine::new(EngineOptions {
                enabled,
                suggest_vn_complete: true,
                auto_capitalize: false,
                style_learning_enabled: true,
                ..Default::default()
            });
            for c in learn.chars() {
                let _ = e.key(&down(c));
                assert_eq!(e.peek_completion(), e.peek_completion_uncached());
            }
            for c in retype.chars() {
                let _ = e.key(&down(c));
                assert_eq!(
                    e.peek_completion(),
                    e.peek_completion_uncached(),
                    "{learn}/{c}"
                );
            }
            let target = learn.trim();
            let mut typed: String = retype.to_string();
            for _ in 0..16 {
                let cached = e.peek_completion();
                assert_eq!(
                    cached,
                    e.peek_completion_uncached(),
                    "{learn} sau '{typed}'"
                );
                let Some(g) = cached else { break };
                assert_eq!(
                    format!("{typed}{g}"),
                    target,
                    "chữ mờ phải hoàn tất từ đã học"
                );
                let next = g.chars().next().unwrap();
                if g.chars().count() == 1 {
                    break;
                }
                let _ = e.key(&down(next));
                typed.push(next);
            }
            shifts += e.ghost_cache_stats().shifts;
        }
    }
    assert!(shifts > 0, "đường dịch O(1) phải chạy với tầng yếu thắng");
}
