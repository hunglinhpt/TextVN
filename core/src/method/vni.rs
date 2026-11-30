// SPDX-License-Identifier: GPL-3.0-or-later
//! VNI (P0-1 §1 `method/vni.rs`) — kiểu gõ dùng **chữ số**:
//!
//! | Key | Tác dụng |
//! |---|---|
//! | `1` `2` `3` `4` `5` | sắc · huyền · hỏi · ngã · nặng |
//! | `6` | `â` `ê` `ô` (mũ) |
//! | `7` | `ơ` `ư` (sừng) — cụm `uo` → `ươ` |
//! | `8` | `ă` (breve) |
//! | `9` | `đ` |
//! | `0` | gỡ **dấu thanh** của từ đang gõ (mũ/sừng/breve/`đ` giữ nguyên) — như Telex `z` |
//!
//! - Marker không áp được (không có âm đích) → gõ **literal** (`abc6` → `abc6` khi không
//!   có âm nào nhận mũ). Bấm lại marker đã áp → gỡ dạng + literal (`a66` → `a6`).
//! - Chữ số là **một phần của từ** (không phải ranh giới) → `method::is_word_char`.
//! - Quy ước undo marker chưa có oracle UniKey → ghi `docs/10-shared/P0-REVIEW-LOG.md`.

use super::keys_generated::vni as keys;
use super::DiacriticStyle;
use crate::transform::stroke::{is_plain_d, is_stroke, to_plain, to_stroke};
use crate::transform::tone::{apply_key, remove_tone};
use crate::transform::undo::{mark_horn, mark_vowel, Marked};

/// Chữ số 0..=9 là marker của VNI (engine coi là ký tự của từ, không phải ranh giới).
/// Nguồn: `data/tables/vni.toml` → `keys_generated::vni::is_marker`.
pub fn is_marker(c: char) -> bool {
    keys::is_marker(c)
}

#[derive(Default)]
struct VniState {
    undone_digits: [bool; 10], // '0'..='9'
}

/// Fold chuỗi phím của một từ → chuỗi hiển thị.
pub fn fold(raw: &[char], style: DiacriticStyle, free_marking: bool) -> Vec<char> {
    let mut out = Vec::with_capacity(raw.len());
    fold_into(raw, style, free_marking, &mut out);
    out
}

/// LOOP-5: biến thể tái sử dụng `out` (0 cấp phát khi `out` đủ capacity).
pub(crate) fn fold_into(
    raw: &[char],
    style: DiacriticStyle,
    free_marking: bool,
    out: &mut Vec<char>,
) {
    fold_impl::<false>(
        raw,
        style,
        free_marking,
        out,
        &mut Vec::new(),
        |_, _, _, _| {},
    );
}

/// LOOP-5: `out` + `before` do người gọi giữ (tái dùng giữa các lần fold).
pub(crate) fn fold_steps(
    raw: &[char],
    style: DiacriticStyle,
    free_marking: bool,
    out: &mut Vec<char>,
    before: &mut Vec<char>,
    on_step: impl FnMut(usize, char, &[char], &[char]),
) {
    fold_impl::<true>(raw, style, free_marking, out, before, on_step);
}

fn fold_impl<const TRACK: bool>(
    raw: &[char],
    style: DiacriticStyle,
    free_marking: bool,
    out: &mut Vec<char>,
    before: &mut Vec<char>,
    mut on_step: impl FnMut(usize, char, &[char], &[char]),
) {
    out.clear();
    let mut state = VniState::default();
    for (i, &c) in raw.iter().enumerate() {
        if TRACK {
            before.clear();
            before.extend_from_slice(out);
        }
        push_key(out, c, style, free_marking, &mut state);
        if TRACK {
            on_step(i, c, before, out);
        }
    }
}

fn push_key(out: &mut Vec<char>, c: char, style: DiacriticStyle, free: bool, state: &mut VniState) {
    if c.is_ascii_digit() {
        let d = (c as u8 - b'0') as usize;
        if state.undone_digits[d] {
            out.push(c);
            return;
        }
    }

    // 1..5 — dấu thanh (dùng chung logic Telex: bấm lại đúng dấu → literal)
    if let Some(tone) = keys::tone_of_key(c) {
        if apply_key(out, tone, c, style, free) && c.is_ascii_digit() {
            state.undone_digits[(c as u8 - b'0') as usize] = true;
        }
        return;
    }
    // 6 — mũ · 7 — sừng · 8 — breve: tất cả lấy từ bảng data, không hardcode.
    if keys::CIRCUMFLEX.iter().any(|&(k, _, _)| k == c) {
        if mark_vowel(out, c, &keys::CIRCUMFLEX) == Some(Marked::Undone) && c.is_ascii_digit() {
            state.undone_digits[(c as u8 - b'0') as usize] = true;
        }
    } else if keys::HORN.iter().any(|&(k, _, _)| k == c) {
        if mark_horn(out, c, &keys::HORN) == Some(Marked::Undone) && c.is_ascii_digit() {
            state.undone_digits[(c as u8 - b'0') as usize] = true;
        }
    } else if keys::BREVE.iter().any(|&(k, _, _)| k == c) {
        if mark_vowel(out, c, &keys::BREVE) == Some(Marked::Undone) && c.is_ascii_digit() {
            state.undone_digits[(c as u8 - b'0') as usize] = true;
        }
    } else if keys::TONE_REMOVE_KEY == Some(c) {
        // `0` gỡ dấu thanh như Telex `z` (UniKey `vneTone0`, R2-69 — bản cũ xoá cả mũ/sừng/`đ`
        // nên `đường`+`0` ra `duong`, rồi auto-restore trả về `d9u7o7ng20`). Chỉ là phím gỡ dấu
        // khi thực sự có dấu thanh; nếu không, giữ chữ số để không nuốt số điện thoại/OTP.
        if !remove_tone(out) {
            out.push(c);
        }
    } else if c == keys::STROKE_KEY {
        // 9 — đ
        if stroke(out, c) && c.is_ascii_digit() {
            state.undone_digits[(c as u8 - b'0') as usize] = true;
        }
    } else if is_plain_d(c) {
        // `d` + `d` → đ (VNI dùng `9`, nhưng giữ thói quen gõ đôi cho dễ dùng)
        if let Some(&last) = out.last() {
            if is_stroke(last) {
                let idx = out.len() - 1;
                out[idx] = to_plain(last);
                return;
            }
        }
        out.push(c);
    } else {
        out.push(c);
    }
}

/// `9`: `d` gần nhất → `đ`; đã `đ` → gỡ + literal; không có `d` → literal.
/// Trả về true nếu vừa gỡ `đ` về `d` + literal (undone).
fn stroke(out: &mut Vec<char>, key: char) -> bool {
    let Some(idx) = out.iter().rposition(|&ch| is_plain_d(ch) || is_stroke(ch)) else {
        out.push(key);
        return false;
    };
    if is_stroke(out[idx]) {
        out[idx] = to_plain(out[idx]);
        out.push(key);
        true
    } else {
        out[idx] = to_stroke(out[idx]);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> String {
        fold(&s.chars().collect::<Vec<_>>(), DiacriticStyle::New, true)
            .into_iter()
            .collect()
    }

    fn o(s: &str) -> String {
        fold(&s.chars().collect::<Vec<_>>(), DiacriticStyle::Old, true)
            .into_iter()
            .collect()
    }

    #[test]
    fn golden_duong() {
        // d9 → đ · uo7 → ươ · 2 → huyền
        assert_eq!(n("d9uo7ng2"), "đường");
        assert_eq!(n("d9u7o7ng2"), "đường");
        assert_eq!(n("d9uong2"), "đuòng"); // không sừng → 2 áp lên 'o'
    }

    #[test]
    fn vni_repetition_freeze() {
        // Dấu thanh 1
        assert_eq!(n("a1"), "á");
        assert_eq!(n("a11"), "a1");
        assert_eq!(n("a111"), "a11");
        // Mũ 6
        assert_eq!(n("a6"), "â");
        assert_eq!(n("a66"), "a6");
        assert_eq!(n("a666"), "a66");
        // Sừng 7
        assert_eq!(n("u7"), "ư");
        assert_eq!(n("u77"), "u7");
        assert_eq!(n("u777"), "u77");
        // Breve 8
        assert_eq!(n("a8"), "ă");
        assert_eq!(n("a88"), "a8");
        assert_eq!(n("a888"), "a88");
        // Đ 9
        assert_eq!(n("d9"), "đ");
        assert_eq!(n("d99"), "d9");
        assert_eq!(n("d999"), "d99");
    }

    #[test]
    fn stroke_and_undo() {
        assert_eq!(n("d9"), "đ");
        assert_eq!(n("d99"), "d9"); // đã đ → gỡ + literal
        assert_eq!(n("a9"), "a9"); // không có d → literal
    }

    #[test]
    fn vowel_marks_and_undo() {
        assert_eq!(n("a6"), "â");
        assert_eq!(n("a66"), "a6");
        assert_eq!(n("e6"), "ê");
        assert_eq!(n("o6"), "ô");
        assert_eq!(n("a8"), "ă");
        assert_eq!(n("u7"), "ư");
        assert_eq!(n("o7"), "ơ");
        assert_eq!(n("i6"), "i6"); // i không nhận mũ → literal
        assert_eq!(n("uo77"), "uo7"); // cặp `ươ` gỡ cả cặp + literal (R2-63)
                                      // Đổi dấu trên cùng âm (R2-70, UniKey).
        assert_eq!(n("a68"), "ă");
        assert_eq!(n("a86"), "â");
        assert_eq!(n("o67"), "ơ");
        assert_eq!(n("o76"), "ô");
        assert_eq!(n("muo6n7"), "mươn");
    }

    #[test]
    fn tone_replacement_and_styles() {
        assert_eq!(n("hoa2"), "hoà"); // style mới: dấu ở âm cuối cụm
        assert_eq!(o("hoa2"), "hòa"); // style cũ: dấu ở âm đầu cụm
        assert_eq!(o("hoa1"), "hóa");
        assert_eq!(n("hoa1"), "hoá");
    }

    /// R2-69: `0` chỉ gỡ dấu thanh (UniKey `vneTone0`, như Telex `z`).
    #[test]
    fn zero_removes_tone_only() {
        assert_eq!(n("d9uo7ng2"), "đường");
        assert_eq!(n("d9uo7ng20"), "đương"); // mũ/sừng/đ giữ nguyên
        assert_eq!(n("d9uo7ng200"), "đương0"); // hết dấu thanh → 0 là số thường
        assert_eq!(n("a60"), "â0");
        assert_eq!(n("toan10"), "toan");
        assert_eq!(n("200"), "200");
        assert_eq!(n("0912"), "0912");
        assert_eq!(n("ab0"), "ab0");
        assert_eq!(n("0"), "0");
    }

    #[test]
    fn free_marking_off_requires_adjacent() {
        // dấu vẫn áp vì '2' nằm ngay sau âm cuối
        let strict = fold(
            &"hoa2".chars().collect::<Vec<_>>(),
            DiacriticStyle::New,
            false,
        );
        assert_eq!(strict.iter().collect::<String>(), "hoà");
        // '2' không nằm sau âm → literal (free_marking=false)
        let strict = fold(
            &"h2oa".chars().collect::<Vec<_>>(),
            DiacriticStyle::New,
            false,
        );
        assert_eq!(strict.iter().collect::<String>(), "h2oa");
    }

    #[test]
    fn digits_are_markers() {
        assert!(is_marker('7'));
        assert!(!is_marker('w'));
        assert_eq!(n("abc7"), "abc7"); // không có âm đích → literal
    }
}
