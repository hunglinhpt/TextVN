// SPDX-License-Identifier: GPL-3.0-or-later
//! E210 — kho ô emoji màu đã dựng (logic thuần, không Win32).
//!
//! Dựng một emoji màu lần đầu tốn 5–13 ms; dựng cả trang trong một lần vẽ làm bảng đứng hình 0,5–0,9 giây.
//! Luật EMO-01: lần vẽ KHÔNG BAO GIỜ dựng emoji — chỉ dán ô có sẵn; ô thiếu để khung mờ rồi dựng ngoài lần vẽ
//! (khay: luồng nền; trong ứng dụng: từng lát thời gian ngắn), ô đang nhìn thấy trước, trang kế tiếp sau.

use std::collections::{HashMap, HashSet};

/// Cỡ một ô (đơn vị logic 96 DPI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileSpec {
    /// Cỡ chữ emoji.
    pub font: u16,
    /// Bề rộng ô.
    pub w: u16,
    /// Bề cao ô.
    pub h: u16,
}

impl TileSpec {
    /// Kích thước điểm ảnh ở `dpi`.
    #[must_use]
    pub fn px(self, dpi: u32) -> (u32, u32) {
        let f = |v: u16| (u32::from(v) * dpi.max(1)).div_ceil(96).max(1);
        (f(self.w), f(self.h))
    }

    /// Dung lượng một ô BGRA ở `dpi`.
    #[must_use]
    pub fn bytes(self, dpi: u32) -> usize {
        let (w, h) = self.px(dpi);
        w as usize * h as usize * 4
    }
}

/// Khoá ô: emoji + cỡ.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TileKey {
    /// Emoji (có thể nhiều mã: cờ, da màu, ZWJ).
    pub glyph: Box<str>,
    /// Cỡ ô.
    pub spec: TileSpec,
}

impl TileKey {
    /// Khoá cho `glyph` cỡ `spec`.
    #[must_use]
    pub fn new(glyph: &str, spec: TileSpec) -> Self {
        Self {
            glyph: glyph.into(),
            spec,
        }
    }
}

struct Entry<T> {
    value: T,
    bytes: usize,
    stamp: u64,
}

/// Kho ô có trần dung lượng: đầy thì bỏ ô lâu không dùng, không bao giờ bỏ ô của lần vẽ hiện tại.
pub struct TileCache<T> {
    map: HashMap<TileKey, Entry<T>>,
    bytes: usize,
    max_bytes: usize,
    clock: u64,
    dpi: u32,
}

impl<T> TileCache<T> {
    /// Kho rỗng, trần `max_bytes`.
    #[must_use]
    pub fn new(max_bytes: usize) -> Self {
        Self {
            map: HashMap::new(),
            bytes: 0,
            max_bytes,
            clock: 0,
            dpi: 0,
        }
    }

    /// Bắt đầu một lần vẽ ở `dpi`; đổi DPI ⇒ bỏ hết ô cũ (sai cỡ).
    pub fn begin_frame(&mut self, dpi: u32) {
        if self.dpi != dpi {
            self.clear();
            self.dpi = dpi;
        }
        self.clock += 1;
    }

    /// DPI của các ô đang giữ.
    #[must_use]
    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    /// Bỏ hết ô.
    pub fn clear(&mut self) {
        self.map.clear();
        self.bytes = 0;
    }

    /// Số byte đang giữ.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Ô đã dựng, đánh dấu vừa dùng.
    pub fn get(&mut self, key: &TileKey) -> Option<&T> {
        let e = self.map.get_mut(key)?;
        e.stamp = self.clock;
        Some(&e.value)
    }

    /// Cất ô dựng ở `dpi`; ô khác DPI hiện tại bị bỏ.
    pub fn insert(&mut self, key: TileKey, dpi: u32, value: T) {
        if dpi != self.dpi {
            return;
        }
        let bytes = key.spec.bytes(dpi);
        let entry = Entry {
            value,
            bytes,
            stamp: self.clock,
        };
        if let Some(old) = self.map.insert(key, entry) {
            self.bytes -= old.bytes;
        }
        self.bytes += bytes;
        if self.bytes > self.max_bytes {
            self.evict();
        }
    }

    fn evict(&mut self) {
        let mut old: Vec<(u64, TileKey)> = self
            .map
            .iter()
            .filter(|(_, e)| e.stamp < self.clock)
            .map(|(k, e)| (e.stamp, k.clone()))
            .collect();
        old.sort_by_key(|(s, _)| *s);
        for (_, k) in old {
            if self.bytes <= self.max_bytes {
                break;
            }
            if let Some(e) = self.map.remove(&k) {
                self.bytes -= e.bytes;
            }
        }
    }

    /// Ô còn thiếu theo thứ tự cần: `visible` đủ, rồi `ahead` (trang kế) trong phần dung lượng còn lại. Ô đã có
    /// được đánh dấu vừa dùng ⇒ phần dựng trước không đẩy nhau ra khỏi kho (không dựng đi dựng lại).
    pub fn plan(&mut self, visible: &[TileKey], ahead: &[TileKey]) -> Vec<TileKey> {
        let mut seen: HashSet<&TileKey> = HashSet::new();
        let mut missing = Vec::new();
        let mut used = 0usize;
        for (key, must) in visible
            .iter()
            .map(|k| (k, true))
            .chain(ahead.iter().map(|k| (k, false)))
        {
            if seen.contains(key) {
                continue;
            }
            let cost = key.spec.bytes(self.dpi);
            if !must && used + cost > self.max_bytes {
                break;
            }
            seen.insert(key);
            used += cost;
            if let Some(e) = self.map.get_mut(key) {
                e.stamp = self.clock;
            } else {
                missing.push(key.clone());
            }
        }
        missing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: TileSpec = TileSpec {
        font: 22,
        w: 10,
        h: 10,
    };
    const ONE: usize = 400;

    fn keys(r: std::ops::Range<u32>) -> Vec<TileKey> {
        r.map(|i| TileKey::new(&i.to_string(), SPEC)).collect()
    }

    /// Dương: thứ tự dựng = ô đang thấy trước, trang kế sau; dựng xong thì không còn gì thiếu.
    #[test]
    fn e210_p_o_dang_thay_truoc_va_dung_mot_lan() {
        let mut c = TileCache::new(100 * ONE);
        c.begin_frame(96);
        let (v, a) = (keys(0..3), keys(3..5));
        let miss = c.plan(&v, &a);
        assert_eq!(miss, keys(0..5));
        for k in miss {
            c.insert(k, 96, ());
        }
        assert!(c.plan(&v, &a).is_empty());
        assert!(c.get(&v[0]).is_some());
        assert_eq!(c.bytes(), 5 * ONE);
    }

    /// Âm: ô khác DPI không được cất, đổi DPI bỏ hết ô cũ, khoá trùng không tính hai lần.
    #[test]
    fn e210_n_doi_dpi_va_khoa_trung() {
        let mut c = TileCache::new(100 * ONE);
        c.begin_frame(96);
        let k = keys(0..1);
        c.insert(k[0].clone(), 144, ());
        assert!(c.get(&k[0]).is_none());
        c.insert(k[0].clone(), 96, ());
        c.insert(k[0].clone(), 96, ());
        assert_eq!(c.bytes(), ONE);
        assert_eq!(
            c.plan(&[keys(7..8), keys(7..8)].concat(), &keys(7..8))
                .len(),
            1
        );
        c.begin_frame(192);
        assert!(c.get(&k[0]).is_none());
        assert_eq!(c.bytes(), 0);
    }

    /// Biên: kho đầy ⇒ bỏ ô cũ, giữ ô lần vẽ này; dựng trước bị cắt vừa trần nên không lặp vô hạn.
    #[test]
    fn e210_b_tran_dung_luong_khong_dung_di_dung_lai() {
        let mut c = TileCache::new(4 * ONE);
        c.begin_frame(96);
        for k in keys(100..104) {
            c.insert(k, 96, ());
        }
        c.begin_frame(96);
        let (v, a) = (keys(0..2), keys(2..50));
        let miss = c.plan(&v, &a);
        assert_eq!(miss, keys(0..4));
        for k in miss {
            c.insert(k, 96, ());
        }
        assert_eq!(c.bytes(), 4 * ONE);
        assert!(c.get(&keys(100..101)[0]).is_none());
        for _ in 0..3 {
            c.begin_frame(96);
            assert!(c.plan(&v, &a).is_empty());
        }
        // Trang đang thấy lớn hơn trần: vẫn giữ đủ (không để ô trống mãi).
        let big = keys(200..210);
        c.begin_frame(96);
        for k in c.plan(&big, &[]) {
            c.insert(k, 96, ());
        }
        assert!(c.plan(&big, &[]).is_empty());
    }

    /// Biên: tỉ lệ màn hình lẻ làm tròn LÊN (không cắt mép emoji).
    #[test]
    fn e210_b_kich_thuoc_diem_anh() {
        assert_eq!(SPEC.px(96), (10, 10));
        assert_eq!(SPEC.px(120), (13, 13));
        assert_eq!(SPEC.px(192), (20, 20));
        assert_eq!(SPEC.px(0), (1, 1));
    }
}
