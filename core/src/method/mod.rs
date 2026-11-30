// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng phím → action theo từng kiểu gõ (P0-1 §1 `core/src/method/`).
//!
//! 4 kiểu gõ đã có bảng riêng: `telex`, `simple_telex`, `vni`, `viqr`.
//! Bảng phím là **data**: `data/tables/*.toml` → `cargo xtask gen-tables` → `method/keys_generated.rs`.
//! File từng method giữ phần **logic** (undo marker, cụm `uo`) + đọc bảng đã sinh.

// == GENERATED từ `data/tables/{telex,simple_telex,vni,viqr}.toml` (`cargo xtask gen-tables`)
// — bảng phím của 4 kiểu gõ. KHÔNG sửa tay; logic (undo, cụm uo…) vẫn ở file từng method.
pub mod keys_generated;

pub mod simple_telex;
pub mod telex;
pub mod viqr;
pub mod vni;

use crate::transform::DiacriticStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    #[default]
    Telex,
    Vni,
    Viqr,
    SimpleTelex,
}

impl Method {
    /// Tên method trong `config.v1.json` (P0-3 §1.1).
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Telex => "telex",
            Method::Vni => "vni",
            Method::Viqr => "viqr",
            Method::SimpleTelex => "simple_telex",
        }
    }
}

/// Ký tự thuộc **từ đang gõ** theo method?
///
/// Chữ cái luôn thuộc từ; VNI coi chữ số là marker (`d9`, `uo7`), VIQR coi ký tự dấu câu
/// là marker (`` ` `` `'` `?` `~` `.` `^` `(` `+`). Ký tự khác = **ranh giới từ**.
pub fn is_word_char(c: char, method: Method) -> bool {
    if c.is_alphabetic() {
        return true;
    }
    match method {
        Method::Vni => vni::is_marker(c),
        Method::Viqr => viqr::is_marker(c),
        Method::Telex => matches!(c, '[' | ']'),
        Method::SimpleTelex => false,
    }
}

/// Fold toàn bộ chuỗi phím của một từ → chuỗi hiển thị.
/// `raw` gồm cả marker đã bị nuốt; kết quả khác `raw` nghĩa là có biến đổi.
pub fn fold(raw: &[char], method: Method, style: DiacriticStyle, free_marking: bool) -> Vec<char> {
    fold_caps(raw, method, style, free_marking, false)
}

/// Như [`fold`]; `caps_lock` = từ được gõ khi Caps Lock bật: phím dấu Telex viết hoa
/// (`VIEETJ` → `VIỆT`) vẫn là phím dấu. VNI/VIQR dùng số/dấu câu nên không phụ thuộc.
pub fn fold_caps(
    raw: &[char],
    method: Method,
    style: DiacriticStyle,
    free_marking: bool,
    caps_lock: bool,
) -> Vec<char> {
    let mut out = Vec::with_capacity(raw.len());
    fold_caps_into(raw, method, style, free_marking, caps_lock, &mut out);
    out
}

/// LOOP-5: biến thể tái sử dụng `out` (0 cấp phát trên đường nóng `Engine::key`).
pub(crate) fn fold_caps_into(
    raw: &[char],
    method: Method,
    style: DiacriticStyle,
    free_marking: bool,
    caps_lock: bool,
    out: &mut Vec<char>,
) {
    match method {
        Method::Telex => {
            telex::fold_with_caps_into(raw, style, free_marking, true, caps_lock, out);
        }
        Method::SimpleTelex => {
            telex::fold_with_caps_into(raw, style, free_marking, false, caps_lock, out);
        }
        Method::Vni => vni::fold_into(raw, style, free_marking, out),
        Method::Viqr => viqr::fold_into(raw, style, free_marking, out),
    }
    finish(out, style);
}

/// Các vị trí phím hoàn tác cần bỏ trong `raw` (E50/E60/E61):
/// - `unambiguous_drops`: phím hoàn tác chắc chắn (`x`/`j`/mũ/sừng/gạch/VNI/VIQR/QuickTelex/bộ 3
///   chữ giống nhau/hoàn tác sau phụ âm cuối từ/phím thanh bị ghi đè không thuộc `s|f|r`).
/// - `ambiguous_drops`: phím `s`/`f`/`r` có thể vừa là hoàn tác UniKey vừa là phụ âm đôi EN.
/// - `overwritten_tone_drops`: phím thanh `s`/`f`/`r` đã bị phím thanh khác ghi đè rồi mới hoàn tác
///   (`asxx` vs `userss`) — giữ lại nếu bỏ riêng `unambiguous_drops` đã ra từ EN chuẩn, bỏ nốt
///   khi chuỗi trung gian không phải từ EN.
/// - `tone_strip_at_end`: từ kết thúc bằng phím gỡ dấu `z`/`0` (và tối đa lặp chính phím đó)
///   sau khi vừa gỡ dấu thanh thành công — giữ nguyên `display` khi `raw` không phải từ EN.
pub(crate) struct FoldEffective {
    pub unambiguous_drops: Vec<usize>,
    pub ambiguous_drops: Vec<usize>,
    pub overwritten_tone_drops: Vec<usize>,
    pub tone_strip_at_end: bool,
}

/// LOOP-5: ba danh sách vị trí trả về bộ đệm thread-local khi người gọi dùng xong (lần fold sau tái dùng).
impl Drop for FoldEffective {
    fn drop(&mut self) {
        let set = [
            std::mem::take(&mut self.unambiguous_drops),
            std::mem::take(&mut self.ambiguous_drops),
            std::mem::take(&mut self.overwritten_tone_drops),
        ];
        let _ = FOLD_SCRATCH.try_with(|c| {
            if let Some(mut s) = c.take() {
                // Nhiều `FoldEffective` có thể sống cùng lúc (gọi lồng) ⇒ giữ vài bộ.
                if s.drop_sets.len() < DROP_SETS_MAX {
                    s.drop_sets.push(set);
                }
                c.set(Some(s));
            }
        });
    }
}

/// Số bộ danh sách vị trí giữ lại (đủ cho các `FoldEffective` sống đồng thời trên một ranh giới từ).
const DROP_SETS_MAX: usize = 4;

#[derive(Clone, Default)]
struct VowelMarks {
    circ: Option<usize>,
    horn: Option<usize>,
    replaced: Vec<usize>,
}

struct UndoTracker {
    method: Method,
    caps_lock: bool,
    marks: Vec<VowelMarks>,
    strokes: Vec<Option<usize>>,
    tone_history: Vec<usize>,
    tone_strip_idx: Option<usize>,
    uo_confirm_w: Option<usize>,
    standalone_src: Option<usize>,
    unambiguous_drops: Vec<usize>,
    ambiguous_drops: Vec<usize>,
    overwritten_tone_drops: Vec<usize>,
}

/// LOOP-5: bộ đệm tái dùng của [`fold_effective_caps`] (chạy ở mỗi ranh giới từ — auto-restore). Thread-local vì hàm
/// gọi từ `&self`; lấy ra bằng `mem::take` (gọi lồng nhau ⇒ bản rỗng mới, vẫn đúng) và trả lại cuối hàm.
#[derive(Default)]
struct FoldScratch {
    marks: Vec<VowelMarks>,
    strokes: Vec<Option<usize>>,
    tone_history: Vec<usize>,
    out: Vec<char>,
    before: Vec<char>,
    /// Bộ `[unambiguous, ambiguous, overwritten]` trả lại từ `FoldEffective::drop`.
    drop_sets: Vec<[Vec<usize>; 3]>,
    /// LOOP-5b: bộ đệm của [`keys_for_into`] (Backspace trong từ).
    kf_got: Vec<char>,
    kf_want: Vec<char>,
    kf_bare: Vec<char>,
}

thread_local! {
    static FOLD_SCRATCH: std::cell::Cell<Option<FoldScratch>> = const { std::cell::Cell::new(None) };
}

fn take_fold_scratch() -> FoldScratch {
    FOLD_SCRATCH
        .try_with(std::cell::Cell::take)
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn put_fold_scratch(s: FoldScratch) {
    let _ = FOLD_SCRATCH.try_with(|c| c.set(Some(s)));
}

impl UndoTracker {
    fn new(method: Method, caps_lock: bool, len: usize, scratch: &mut FoldScratch) -> Self {
        let mut marks = std::mem::take(&mut scratch.marks);
        let mut strokes = std::mem::take(&mut scratch.strokes);
        let mut tone_history = std::mem::take(&mut scratch.tone_history);
        let [mut unambiguous_drops, mut ambiguous_drops, mut overwritten_tone_drops] =
            scratch.drop_sets.pop().unwrap_or_default();
        for v in [
            &mut tone_history,
            &mut unambiguous_drops,
            &mut ambiguous_drops,
            &mut overwritten_tone_drops,
        ] {
            v.clear();
            v.reserve(len.max(crate::MAX_WORD_KEYS));
        }
        marks.clear();
        strokes.clear();
        // Dự trữ đủ một từ dài nhất ngay lần đầu ⇒ từ dài hơn từ trước không phải nới lại.
        marks.reserve(len.max(crate::MAX_WORD_KEYS));
        strokes.reserve(len.max(crate::MAX_WORD_KEYS));
        Self {
            method,
            caps_lock,
            marks,
            strokes,
            tone_history,
            tone_strip_idx: None,
            uo_confirm_w: None,
            standalone_src: None,
            unambiguous_drops,
            ambiguous_drops,
            overwritten_tone_drops,
        }
    }

    fn is_strip_key(method: Method, caps_lock: bool, c: char) -> bool {
        let key = if caps_lock { c.to_ascii_lowercase() } else { c };
        match method {
            Method::Telex | Method::SimpleTelex => key == 'z',
            Method::Vni => c == '0',
            Method::Viqr => false,
        }
    }

    fn first_tone(s: &[char]) -> usize {
        s.iter()
            .find_map(|&ch| {
                crate::transform::vowel_table::locate(ch)
                    .map(|(_, t)| t)
                    .filter(|&t| t > 0)
            })
            .unwrap_or(0)
    }

    fn has_uo_hook_pair(s: &[char]) -> bool {
        use crate::transform::vowel_table::{locate, O_HOOK, U_HOOK};
        s.windows(2).any(|w| {
            matches!(locate(w[0]), Some((U_HOOK, _))) && matches!(locate(w[1]), Some((O_HOOK, _)))
        })
    }

    fn is_horn_breve_key(method: Method, c: char) -> bool {
        let lc = c.to_ascii_lowercase();
        match method {
            Method::Telex => matches!(lc, 'w' | '[' | ']'),
            Method::SimpleTelex => lc == 'w',
            Method::Vni => matches!(c, '7' | '8'),
            Method::Viqr => matches!(c, '+' | '('),
        }
    }

    fn step(&mut self, i: usize, c: char, before: &[char], after: &[char], raw: &[char]) {
        use crate::transform::stroke::{is_plain_d, is_stroke};
        use crate::transform::tone::is_vowel;
        use crate::transform::vowel_table::{
            locate, A, A_BREVE, A_CIRC, E, E_CIRC, O, O_CIRC, O_HOOK, U, U_HOOK,
        };

        let before_tone = Self::first_tone(before);
        let after_tone = Self::first_tone(after);
        if after_tone > 0 && after_tone != before_tone {
            self.tone_history.push(i);
            self.tone_strip_idx = None;
        } else if before_tone > 0 && after_tone == 0 {
            if after.len() == before.len() && Self::is_strip_key(self.method, self.caps_lock, c) {
                self.tone_strip_idx = Some(i);
                self.tone_history.clear();
            } else if let Some(prev) = self.tone_history.pop() {
                // LOOP-5b: đọc phần còn lại tại chỗ rồi xoá cuối khối (trước đây `mem::take` bỏ bộ đệm ⇒ cấp phát lại).
                if after.len() != before.len()
                    && i == prev + 1
                    && raw[prev].eq_ignore_ascii_case(&c)
                {
                    let prev_ch = raw[prev].to_ascii_lowercase();
                    // BUG-4: chỉ xem sau phụ âm là unambiguous ở cuối từ (`i + 1 == raw.len()`),
                    // tránh rớt `ss`/`ff`/`rr` giữa từ EN (`newsstand`, `transship`, `andersson`).
                    let trailing_after_consonant = i + 1 == raw.len()
                        && prev > 0
                        && !matches!(
                            raw[prev - 1].to_ascii_lowercase(),
                            'a' | 'e' | 'i' | 'o' | 'u' | 'y'
                        );
                    let prev_unambiguous =
                        !matches!(prev_ch, 's' | 'f' | 'r') || trailing_after_consonant;
                    if prev_unambiguous {
                        self.unambiguous_drops.push(prev);
                    } else {
                        self.ambiguous_drops.push(prev);
                    }
                    // BUG-6: chỉ coi các phím thanh ngay trước đó (`idx + 1 == next`) tạo chuỗi sửa
                    // dấu liên tiếp (`asxx`, `a122`, `a'~~`) là phím bị ghi đè cần gỡ; phím thanh cũ
                    // cách bởi ký tự khác (`x` trong `axioss`) thuộc phần chữ của từ, không được xoá.
                    // Chỉ đẩy `s`/`f`/`r` vào `overwritten_tone_drops` khi bản thân `prev` thuộc
                    // `unambiguous_drops`, tránh fallback xoá chữ ở giữa mà vẫn giữ trigger (`userssa` → `usessa`).
                    let mut chain_end = prev;
                    for &idx in self.tone_history.iter().rev() {
                        if idx + 1 != chain_end {
                            break;
                        }
                        chain_end = idx;
                        let ch = raw[idx].to_ascii_lowercase();
                        if !ch.is_ascii_alphabetic() || !matches!(ch, 's' | 'f' | 'r') {
                            self.unambiguous_drops.push(idx);
                        } else if prev_unambiguous {
                            self.overwritten_tone_drops.push(idx);
                        }
                    }
                }
                self.tone_history.clear();
            }
        }

        // Theo dõi `w` / `[` / `]` đứng riêng → `ư` / `ơ`, hoàn tác thành literal.
        let reverted_standalone = after.len() == before.len()
            && after.last().copied() == Some(c)
            && before
                .last()
                .copied()
                .is_some_and(|ch| matches!(ch, 'ư' | 'Ư' | 'ơ' | 'Ơ'));
        if reverted_standalone {
            if let Some(prev) = self.standalone_src.take() {
                if i == prev + 1 && raw[prev].eq_ignore_ascii_case(&c) {
                    self.unambiguous_drops.push(prev);
                }
            }
        } else if after.len() == before.len() + 1
            && self.method == Method::Telex
            && ((c.eq_ignore_ascii_case(&'w')
                && !before.iter().any(|&ch| is_vowel(ch))
                && matches!(after.last(), Some('ư' | 'Ư')))
                || matches!(
                    (c, after.last()),
                    ('[', Some('ơ' | 'Ơ')) | (']', Some('ư' | 'Ư'))
                ))
        {
            self.standalone_src = Some(i);
        } else if before != after {
            self.standalone_src = None;
        }

        // Telex: `w` đầu xác nhận cặp `ươ` đã tự nâng trước đó (không đổi glyph).
        if matches!(self.method, Method::Telex | Method::SimpleTelex)
            && c.eq_ignore_ascii_case(&'w')
            && after == before
            && self.uo_confirm_w.is_none()
            && Self::has_uo_hook_pair(before)
        {
            self.uo_confirm_w = Some(i);
        }

        let common = before.len().min(after.len());
        for p in 0..common {
            if !is_stroke(before[p]) && is_stroke(after[p]) {
                self.strokes[p] = Some(i);
            } else if is_stroke(before[p]) && is_plain_d(after[p]) {
                if let Some(prev) = self.strokes[p].take() {
                    // BUG-9: hỗ trợ cả late-stroke undo từ `dd` đầu từ (`ddad`, `ddongd`, `d9a9`)
                    // nhưng giữ nguyên từ không có `dd` đôi đầu từ (`deadend`).
                    if i == prev + 1
                        || (after.len() == before.len() + 1
                            && raw[prev].eq_ignore_ascii_case(&c)
                            && prev > 0
                            && raw[prev - 1].eq_ignore_ascii_case(&'d'))
                    {
                        self.unambiguous_drops.push(prev);
                        if after.len() == before.len() {
                            // VNI `d9d`: phím `d` thứ hai vừa gỡ gạch vừa không đẩy thêm.
                            self.unambiguous_drops.push(i);
                        }
                    }
                } else if after.len() == before.len() {
                    self.unambiguous_drops.push(i);
                }
            }

            if let (Some((be, _)), Some((ae, _))) = (locate(before[p]), locate(after[p])) {
                if be != ae {
                    if matches!(ae, A_CIRC | E_CIRC | O_CIRC) {
                        if let Some(old_horn) = self.marks[p].horn.take() {
                            self.marks[p].replaced.push(old_horn);
                        }
                        if ae == O_CIRC && matches!(be, O_HOOK) {
                            if let Some(confirm_w) = self.uo_confirm_w.take() {
                                self.marks[p].replaced.push(confirm_w);
                            }
                        }
                        self.marks[p].circ = Some(i);
                    } else if matches!(be, A_CIRC | E_CIRC | O_CIRC) && matches!(ae, A | E | O) {
                        if let Some(prev) = self.marks[p].circ.take() {
                            if i == prev + 1 {
                                self.unambiguous_drops.push(prev);
                                self.unambiguous_drops.append(&mut self.marks[p].replaced);
                            } else {
                                self.marks[p].replaced.clear();
                            }
                        }
                    } else if matches!(ae, A_BREVE | O_HOOK | U_HOOK) {
                        if Self::is_horn_breve_key(self.method, c) {
                            if let Some(old_circ) = self.marks[p].circ.take() {
                                self.marks[p].replaced.push(old_circ);
                            }
                            self.marks[p].horn = Some(i);
                        } else {
                            self.marks[p].circ = None;
                        }
                    } else if matches!(be, A_BREVE | O_HOOK | U_HOOK) && matches!(ae, A | O | U) {
                        // BUG-10 & E61 Audit: chỉ ăn `marks[p].horn` / `uo_confirm_w` khi phím hiện tại
                        // là phím sừng/breve (`w`), không ăn khi `'o'` chuyển `ươ` → `uô` (`chuowot`, `muowoc`, `dduowok`).
                        if Self::is_horn_breve_key(self.method, c) {
                            if let Some(prev) = self.marks[p].horn.take() {
                                if i == prev + 1 {
                                    self.unambiguous_drops.push(prev);
                                    self.unambiguous_drops.append(&mut self.marks[p].replaced);
                                } else {
                                    self.marks[p].replaced.clear();
                                }
                            }
                            if let Some(prev) = self.uo_confirm_w.take() {
                                if i == prev + 1 {
                                    self.unambiguous_drops.push(prev);
                                }
                            }
                        } else {
                            self.marks[p].horn = None;
                            self.marks[p].replaced.clear();
                        }
                    }
                }
            }
        }

        while self.marks.len() < after.len() {
            self.marks.push(VowelMarks::default());
            self.strokes.push(None);
        }
    }
}

/// Fold và thu thập các vị trí phím tạo-dấu-rồi-hoàn-tác (E50/E60/E61), giữ nguyên
/// đường nóng `fold_caps` không cấp phát thêm bộ nhớ.
pub(crate) fn fold_effective_caps(
    raw: &[char],
    method: Method,
    style: DiacriticStyle,
    free_marking: bool,
    caps_lock: bool,
    quick_telex: bool,
) -> FoldEffective {
    let mut scratch = take_fold_scratch();
    let mut tracker = UndoTracker::new(method, caps_lock, raw.len(), &mut scratch);
    let mut out = std::mem::take(&mut scratch.out);
    let mut before = std::mem::take(&mut scratch.before);
    let step = |i, c, b: &[char], a: &[char]| tracker.step(i, c, b, a, raw);
    match method {
        Method::Telex => telex::fold_with_caps_steps(
            raw,
            style,
            free_marking,
            true,
            caps_lock,
            &mut out,
            &mut before,
            step,
        ),
        Method::SimpleTelex => telex::fold_with_caps_steps(
            raw,
            style,
            free_marking,
            false,
            caps_lock,
            &mut out,
            &mut before,
            step,
        ),
        Method::Vni => vni::fold_steps(raw, style, free_marking, &mut out, &mut before, step),
        Method::Viqr => viqr::fold_steps(raw, style, free_marking, &mut out, &mut before, step),
    }
    finish(&mut out, style);
    if quick_telex
        && matches!(method, Method::Telex | Method::SimpleTelex)
        && crate::post::quick_telex::apply_with_undo(&mut out)
    {
        if let Some(&first) = raw.first() {
            if let Some((idx, _)) = raw
                .iter()
                .enumerate()
                .filter(|(_, ch)| ch.eq_ignore_ascii_case(&first))
                .nth(2)
            {
                tracker.unambiguous_drops.push(idx);
            }
        }
    }
    // Ba phím giống nhau liền nhau ⇒ hoàn tác chắc chắn (giữ thứ tự cũ; lọc tại chỗ, không cấp phát).
    let unamb = &mut tracker.unambiguous_drops;
    tracker.ambiguous_drops.retain(|&p| {
        let triple = p + 2 < raw.len()
            && raw[p].is_ascii_alphabetic()
            && raw[p].eq_ignore_ascii_case(&raw[p + 1])
            && raw[p + 1].eq_ignore_ascii_case(&raw[p + 2]);
        if triple {
            unamb.push(p);
        }
        !triple
    });
    let mut remaining_ambiguous = std::mem::take(&mut tracker.ambiguous_drops);
    let tone_strip_at_end = if let Some(strip_idx) = tracker.tone_strip_idx {
        raw[strip_idx + 1..]
            .iter()
            .all(|&ch| UndoTracker::is_strip_key(method, caps_lock, ch))
    } else {
        false
    };
    tracker.unambiguous_drops.sort_unstable();
    tracker.unambiguous_drops.dedup();
    remaining_ambiguous.sort_unstable();
    remaining_ambiguous.dedup();
    tracker.overwritten_tone_drops.sort_unstable();
    tracker.overwritten_tone_drops.dedup();
    put_fold_scratch(FoldScratch {
        marks: std::mem::take(&mut tracker.marks),
        strokes: std::mem::take(&mut tracker.strokes),
        tone_history: std::mem::take(&mut tracker.tone_history),
        out,
        before,
        drop_sets: std::mem::take(&mut scratch.drop_sets),
        kf_got: std::mem::take(&mut scratch.kf_got),
        kf_want: std::mem::take(&mut scratch.kf_want),
        kf_bare: std::mem::take(&mut scratch.kf_bare),
    });
    FoldEffective {
        unambiguous_drops: std::mem::take(&mut tracker.unambiguous_drops),
        ambiguous_drops: remaining_ambiguous,
        overwritten_tone_drops: std::mem::take(&mut tracker.overwritten_tone_drops),
        tone_strip_at_end,
    }
}

/// Bước chuẩn hoá cuối của mọi lần fold: cặp `qư`/`ươ` cuối từ ([`fix_uo`]) rồi dời dấu thanh
/// về đúng chỗ — dấu gõ trước rồi mới gõ tiếp chữ (`hoaf` + `n`, `thuyr` + `eenf`).
pub fn finish(out: &mut [char], style: DiacriticStyle) {
    fix_uo(out);
    crate::transform::tone::normalize_tone(out, style);
}

/// Phím chuẩn (theo `method`) gõ ra ký tự **không dấu thanh** `ch`: chữ gốc rồi phím dấu phụ
/// ngay sau (`â` → `aa`/`a6`/`a^`, `ư` → `uw`/`u7`/`u+`, `ă` → `aw`/`a8`/`a(`), `đ` →
/// `dd`/`d9`. Ký tự khác → chính nó. Bảng lấy từ `keys_generated` (data).
/// LOOP-5b: tối đa 3 phím trên stack (phím chuẩn ≤ 2, gõ lặp literal thêm 1).
#[derive(Clone, Copy)]
struct SmallKeys {
    k: [char; 3],
    n: usize,
}

impl SmallKeys {
    fn of(keys: &[char]) -> Self {
        let mut s = SmallKeys { k: ['\0'; 3], n: 0 };
        for &c in keys {
            s.push(c);
        }
        s
    }

    fn push(&mut self, c: char) {
        if self.n < self.k.len() {
            self.k[self.n] = c;
            self.n += 1;
        }
    }

    fn as_slice(&self) -> &[char] {
        &self.k[..self.n]
    }
}

fn base_keys(ch: char, method: Method) -> SmallKeys {
    use crate::transform::stroke::is_stroke;
    use crate::transform::vowel_table::{base_entry, form_like, locate};
    use keys_generated as g;
    if is_stroke(ch) {
        let d = if ch == 'Đ' { 'D' } else { 'd' };
        let key = match method {
            Method::Vni => g::vni::STROKE_KEY,
            _ => d,
        };
        return SmallKeys::of(&[d, key]);
    }
    let Some((e, _)) = locate(ch) else {
        return SmallKeys::of(&[ch]);
    };
    let base = form_like(ch, base_entry(e), 0);
    if base_entry(e) == e {
        return SmallKeys::of(&[base]);
    }
    let tables: [&[(char, usize, usize)]; 3] = match method {
        Method::Telex => [&g::telex::CIRCUMFLEX, &g::telex::HORN, &g::telex::BREVE],
        Method::SimpleTelex => [
            &g::simple_telex::CIRCUMFLEX,
            &g::simple_telex::HORN,
            &g::simple_telex::BREVE,
        ],
        Method::Vni => [&g::vni::CIRCUMFLEX, &g::vni::HORN, &g::vni::BREVE],
        Method::Viqr => [&g::viqr::CIRCUMFLEX, &g::viqr::HORN, &g::viqr::BREVE],
    };
    match tables
        .iter()
        .flat_map(|t| t.iter())
        .find(|&&(_, _, to)| to == e)
    {
        Some(&(key, _, _)) => SmallKeys::of(&[base, key]),
        // Kiểu gõ không có phím cho dấu phụ này → không gõ ra được bằng phím chuẩn.
        None => SmallKeys::of(&[ch]),
    }
}

/// Phím dấu thanh `tone` (1..=5) của `method`.
fn tone_key(method: Method, tone: usize) -> Option<char> {
    use keys_generated as g;
    let keys = match method {
        Method::Telex => &g::telex::TONE_KEYS,
        Method::SimpleTelex => &g::simple_telex::TONE_KEYS,
        Method::Vni => &g::vni::TONE_KEYS,
        Method::Viqr => &g::viqr::TONE_KEYS,
    };
    keys.get(tone.checked_sub(1)?).copied()
}

/// Dựng một chuỗi phím (theo `method`) mà `fold` gõ ra đúng `target` — engine dùng sau
/// Backspace (R2-55): Backspace xoá **một ký tự đang hiển thị** như UniKey, nên `raw` phải
/// được dựng lại cho khớp chữ còn lại để phím gõ tiếp vẫn biến đổi đúng.
///
/// `fold` là hàm fold của engine (đủ tuỳ chọn: kiểu dấu, đặt dấu tự do, Caps Lock, Quick
/// Telex). Từng ký tự (đã bỏ dấu thanh) thử phím chuẩn rồi phím chuẩn gõ lặp (gõ literal:
/// `as` = `ass`, `a6` = `a66`), kiểm lại bằng `fold` ở mỗi bước; dấu thanh đặt ngay sau
/// nguyên âm cuối (hợp cả chế độ đặt dấu chặt) hoặc cuối chuỗi. Kết quả `fold` được phép
/// khác `target` đúng ở bước chuẩn hoá cuối từ ([`finish`]: `đượ` gõ ra `đuợ` cho tới khi gõ
/// tiếp âm cuối). `None` khi không dựng được.
pub fn keys_for(
    target: &[char],
    method: Method,
    style: DiacriticStyle,
    fold: impl Fn(&[char]) -> Vec<char>,
) -> Option<Vec<char>> {
    let mut keys = Vec::with_capacity(target.len() * 2 + 1);
    let found = keys_for_into(
        target,
        method,
        style,
        |k, out| {
            out.clear();
            out.extend_from_slice(&fold(k));
        },
        &mut keys,
    );
    found.then_some(keys)
}

/// LOOP-5b: như [`keys_for`] nhưng ghi vào `keys` (xoá trước) và `fold` ghi vào bộ đệm của người gọi; bộ đệm trung gian
/// thread-local ⇒ Backspace trong từ không cấp phát. `false` = không dựng được (`keys` khi đó không xác định).
pub(crate) fn keys_for_into(
    target: &[char],
    method: Method,
    style: DiacriticStyle,
    mut fold: impl FnMut(&[char], &mut Vec<char>),
    keys: &mut Vec<char>,
) -> bool {
    let mut sc = take_fold_scratch();
    let mut got = std::mem::take(&mut sc.kf_got);
    let mut want = std::mem::take(&mut sc.kf_want);
    let mut bare = std::mem::take(&mut sc.kf_bare);
    let found = keys_for_impl(
        target, method, style, &mut fold, keys, &mut got, &mut want, &mut bare,
    );
    sc.kf_got = got;
    sc.kf_want = want;
    sc.kf_bare = bare;
    put_fold_scratch(sc);
    found
}

#[allow(clippy::too_many_arguments)]
fn keys_for_impl(
    target: &[char],
    method: Method,
    style: DiacriticStyle,
    fold: &mut impl FnMut(&[char], &mut Vec<char>),
    keys: &mut Vec<char>,
    got: &mut Vec<char>,
    finished: &mut Vec<char>,
    bare: &mut Vec<char>,
) -> bool {
    use crate::transform::tone::{current_tone, is_vowel, strip_tone};
    let mut folds_to = |keys: &[char], want: &[char]| -> bool {
        fold(keys, got);
        if got.as_slice() == want {
            return true;
        }
        finished.clear();
        finished.extend_from_slice(want);
        finish(finished, style);
        *got == *finished
    };
    bare.clear();
    bare.extend(target.iter().map(|&c| strip_tone(c)));
    keys.clear();
    keys.reserve(target.len() * 2 + 1);
    let mut after_vowel = 0;
    for i in 0..bare.len() {
        let ch = bare[i];
        let canon = base_keys(ch, method);
        let mut literal = canon;
        let Some(&last) = canon.as_slice().last() else {
            return false;
        };
        literal.push(last);
        let n = keys.len();
        let mut found = false;
        let bracket: Option<SmallKeys> = if method == Method::Telex {
            match ch {
                'ơ' | 'Ơ' => Some(SmallKeys::of(&['['])),
                'ư' | 'Ư' => Some(SmallKeys::of(&[']'])),
                _ => None,
            }
        } else {
            None
        };
        for cand in [Some(canon), Some(literal), bracket].into_iter().flatten() {
            keys.extend_from_slice(cand.as_slice());
            if folds_to(keys, &bare[..=i]) {
                found = true;
                break;
            }
            keys.truncate(n);
        }
        if !found {
            return false;
        }
        if is_vowel(ch) {
            after_vowel = keys.len();
        }
    }
    let tone = current_tone(target);
    if tone == 0 {
        return true;
    }
    let Some(key) = tone_key(method, tone) else {
        return false;
    };
    // `bare` hết dùng ⇒ làm bản thử.
    for pos in [after_vowel, keys.len()] {
        bare.clear();
        bare.extend_from_slice(keys);
        bare.insert(pos, key);
        if folds_to(bare, target) {
            keys.clear();
            keys.extend_from_slice(bare);
            return true;
        }
    }
    false
}

/// Chuẩn hoá cặp `u`/`ư` + `ơ` sau khi fold (mọi kiểu gõ):
/// - `qư` không tồn tại: `u` của `qu` là phụ âm → `quơ`, `quở` (VNI `quo7`, Telex `quow`).
/// - `ươ` không đứng cuối âm tiết (luôn có âm cuối: ươc, ươi, ương…), còn `uơ` thì có
///   (`thuở`, `huơ`, `khuơ`) → cặp `ươ` ở cuối từ là `uơ`. Từ còn gõ tiếp thì fold lại từ
///   đầu nên `thuow` → `thuơ` rồi `thuowng` → `thương`.
fn fix_uo(out: &mut [char]) {
    use crate::transform::tone::tone_of;
    use crate::transform::vowel_table::{form_like, locate};
    use crate::transform::vowel_table_generated::{O_HOOK, U, U_HOOK};
    let is = |c: char, e: usize| matches!(locate(c), Some((x, _)) if x == e);
    for i in 1..out.len() {
        if matches!(out[i - 1], 'q' | 'Q') && is(out[i], U_HOOK) {
            out[i] = form_like(out[i], U, tone_of(out[i]).unwrap_or(0));
        }
    }
    let len = out.len();
    if len >= 2 && is(out[len - 1], O_HOOK) && is(out[len - 2], U_HOOK) {
        let u = out[len - 2];
        out[len - 2] = form_like(u, U, tone_of(u).unwrap_or(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(s: &str, m: Method) -> String {
        fold(&s.chars().collect::<Vec<_>>(), m, DiacriticStyle::New, true)
            .into_iter()
            .collect()
    }

    /// 5 key dấu thanh của từng kiểu gõ (dùng cho test bảng sinh).
    fn tone_of_marker_keys(name: &str) -> &'static [char; 5] {
        use super::keys_generated as g;
        match name {
            "telex" => &g::telex::TONE_KEYS,
            "simple_telex" => &g::simple_telex::TONE_KEYS,
            "vni" => &g::vni::TONE_KEYS,
            "viqr" => &g::viqr::TONE_KEYS,
            other => panic!("kiểu gõ lạ: {other}"),
        }
    }

    #[test]
    fn every_method_folds_duong() {
        assert_eq!(f("dduocj", Method::Telex), "được");
        assert_eq!(f("d9uo7c5", Method::Vni), "được");
        assert_eq!(f("ddu+o+c.", Method::Viqr), "được");
        assert_eq!(f("dduocj", Method::SimpleTelex), "được");
    }

    #[test]
    fn word_char_classification() {
        assert!(is_word_char('a', Method::Telex));
        assert!(is_word_char('7', Method::Vni));
        assert!(!is_word_char('7', Method::Telex));
        assert!(is_word_char('.', Method::Viqr));
        assert!(!is_word_char('.', Method::Telex));
        assert!(!is_word_char(' ', Method::Viqr));
    }

    #[test]
    fn method_names_match_config() {
        assert_eq!(Method::Telex.as_str(), "telex");
        assert_eq!(Method::Vni.as_str(), "vni");
        assert_eq!(Method::Viqr.as_str(), "viqr");
        assert_eq!(Method::SimpleTelex.as_str(), "simple_telex");
    }

    /// R2-60: VNI/VIQR gõ dấu phụ **sau cả cụm nguyên âm** (thói quen gõ dấu cuối từ) phải
    /// ra đúng vần, kể cả vần kết thúc bằng bán âm (`tôi`, `câu`, `người`, `rượu`, `lưu`).
    /// Duyệt mọi vần có dấu phụ trong bảng vần × vài âm đầu/âm cuối.
    #[test]
    fn vni_viqr_marks_after_whole_cluster() {
        use crate::transform::undo::unmark;
        use crate::transform::vowel_table::{base_entry, form_like, locate};
        use crate::validate::NUCLEI;
        // (kiểu gõ, phím mũ, phím sừng, phím breve)
        for (m, roof, hook, breve) in [(Method::Vni, '6', '7', '8'), (Method::Viqr, '^', '+', '(')]
        {
            let mut bad = Vec::new();
            for nucleus in NUCLEI {
                let mut base = String::new();
                let mut marks = String::new();
                for ch in nucleus.chars() {
                    let (e, _) = locate(ch).expect("vần chỉ có nguyên âm");
                    base.push(form_like(ch, base_entry(e), 0));
                    let key = match ch {
                        'â' | 'ê' | 'ô' => roof,
                        'ơ' | 'ư' => hook,
                        'ă' => breve,
                        _ => continue,
                    };
                    // `ươ` chỉ cần một phím sừng (cặp `uo` — như `d9uo7ng2`).
                    if !marks.ends_with(key) {
                        marks.push(key);
                    }
                }
                if marks.is_empty() {
                    continue;
                }
                for onset in ["", "t", "ng"] {
                    for coda in ["", "n"] {
                        // `uơ` chỉ đứng cuối âm tiết (`thuở`), `ươ` luôn có âm cuối (`fix_uo`).
                        if (nucleus == "uơ" && !coda.is_empty())
                            || (nucleus == "ươ" && coda.is_empty())
                        {
                            continue;
                        }
                        let keys = format!("{onset}{base}{coda}{marks}");
                        let want = format!("{onset}{nucleus}{coda}");
                        let got: String = f(&keys, m).chars().map(unmark).collect();
                        if got != want {
                            bad.push(format!("{keys} → {got} (cần {want})"));
                        }
                    }
                }
            }
            assert!(bad.is_empty(), "{m:?}: {}", bad.join(", "));
        }
        // Có dấu thanh gõ sau cùng (ca trong báo cáo R2-60).
        for (keys, want) in [
            ("toi6", "tôi"),
            ("cau61", "cấu"),
            ("moi71", "mới"),
            ("gui73", "gửi"),
            ("luu7", "lưu"),
            ("nguoi72", "người"),
            ("ruou75", "rượu"),
            ("yeu61", "yếu"),
            ("khuay61", "khuấy"),
            ("giua74", "giữa"),
        ] {
            assert_eq!(f(keys, Method::Vni), want, "{keys}");
        }
        assert_eq!(f("toi^", Method::Viqr), "tôi");
        assert_eq!(f("moi+'", Method::Viqr), "mới");
        // Cụm không có dạng hợp lệ: giữ hành vi cũ (chỉ âm cuối, hoặc literal).
        assert_eq!(f("ai6", Method::Vni), "ai6");
        assert_eq!(
            f("qui7", Method::Vni),
            "qui7",
            "`u` của `qu` không nhận sừng"
        );
        assert_eq!(f("oa6", Method::Vni), "oâ");
        // Bấm lại marker trên cụm → gỡ dạng + literal (như `a66` → `a6`).
        assert_eq!(f("toi66", Method::Vni), "toi6");
        assert_eq!(f("mua77", Method::Vni), "mua7");
    }

    /// Bảng sinh từ `data/tables/*.toml` phải **tự nhất quán** — `xtask check-tables`
    /// bắt được lệch với data, các test dưới bắt được lỗi trong chính data đó.
    #[test]
    fn generated_key_tables_are_self_consistent() {
        use super::keys_generated as g;
        use crate::transform::vowel_table::VOWEL_ENTRY_COUNT;

        // 1) 5 key dấu thanh khác nhau; `tone_of_key` trả đúng 1..=5 theo thứ tự.
        for (name, tone_of) in [
            ("telex", g::telex::tone_of_key as fn(char) -> Option<usize>),
            (
                "simple_telex",
                g::simple_telex::tone_of_key as fn(char) -> Option<usize>,
            ),
            ("vni", g::vni::tone_of_key as fn(char) -> Option<usize>),
            ("viqr", g::viqr::tone_of_key as fn(char) -> Option<usize>),
        ] {
            let mut seen: Vec<char> = Vec::new();
            for (i, &k) in tone_of_marker_keys(name).iter().enumerate() {
                assert!(!seen.contains(&k), "{name}: key dấu thanh lặp '{k}'");
                seen.push(k);
                assert_eq!(tone_of(k), Some(i + 1), "{name}: tone của '{k}'");
            }
            assert_eq!(seen.len(), 5, "{name}: phải có đúng 5 key dấu thanh");
        }

        // 2) mọi cặp (key, gốc, đích) trỏ tới âm thật, gốc khác đích.
        for table in [
            &g::telex::CIRCUMFLEX[..],
            &g::telex::HORN[..],
            &g::vni::CIRCUMFLEX[..],
            &g::vni::HORN[..],
            &g::vni::BREVE[..],
            &g::viqr::CIRCUMFLEX[..],
            &g::viqr::HORN[..],
            &g::viqr::BREVE[..],
        ] {
            for &(k, from, to) in table {
                assert!(
                    from < VOWEL_ENTRY_COUNT && to < VOWEL_ENTRY_COUNT,
                    "key '{k}' trỏ âm ngoài bảng: {from} → {to}"
                );
                assert_ne!(from, to, "cặp ('{k}') gốc == đích là vô nghĩa");
            }
        }
    }

    /// Simple Telex = Telex trừ phím `w` riêng (nuốt `ww`); bảng phím phải giống hệt —
    /// kể cả bảng sừng `aw ow uw` (R2-61, UniKey `vneHookAll`).
    #[test]
    fn simple_telex_chia_bang_telex_tru_w() {
        use super::keys_generated as g;
        assert_eq!(g::simple_telex::TONE_KEYS, g::telex::TONE_KEYS);
        assert_eq!(g::simple_telex::CIRCUMFLEX, g::telex::CIRCUMFLEX);
        assert_eq!(g::simple_telex::HORN, g::telex::HORN);
        assert_eq!(g::simple_telex::STROKE_KEY, g::telex::STROKE_KEY);
        assert!(g::telex::is_marker('w'));
        assert!(g::simple_telex::is_marker('w'));
        // Không assert thẳng `W_MARKER` (clippy `assertions_on_constants`): so sánh
        // 2 hằng sinh từ data — nếu data đổi thành giống nhau thì test này bắt được.
        assert!(
            g::telex::W_MARKER != g::simple_telex::W_MARKER,
            "Telex và Simple Telex phải khác nhau ở `w`"
        );
    }
}
