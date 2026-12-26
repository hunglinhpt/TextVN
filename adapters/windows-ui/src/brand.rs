// SPDX-License-Identifier: GPL-3.0-or-later
//! BRAND-1 — biểu tượng TextVN mờ ở đầu mọi bảng nổi, để người dùng biết bảng này của TextVN.
//!
//! Điểm ảnh dựng sẵn (`cargo xtask gen-tray-icons`, cùng hình với biểu tượng ở khay), nhúng thẳng vào mã: bảng nổi chạy
//! trong tiến trình của ứng dụng khác nên không nạp thư viện giải mã ảnh trên luồng gõ (E223).

/// Tên hiện mờ cạnh biểu tượng ở bảng không có dòng tiêu đề riêng.
pub const NAME: &str = "TextVN";
/// Cỡ biểu tượng trong bảng nổi (DIP).
pub const SIZE: i32 = 16;
/// Độ đậm của biểu tượng (0–255): đủ nhận ra, không tranh chú ý với nội dung bảng.
pub const OPACITY: u8 = 128;

/// Các khung liền nhau: `[cạnh: u8][cạnh × cạnh × RGBA]`, cạnh tăng dần.
static FRAMES: &[u8] = include_bytes!("../assets/textvn_brand.rgba");

/// Khung vuông lớn nhất không quá `px` (nhỏ hơn mọi khung ⇒ khung nhỏ nhất): `(cạnh, RGBA)`. Không co giãn nên luôn nét.
#[must_use]
pub fn frame(px: i32) -> (i32, &'static [u8]) {
    let mut best: (i32, &'static [u8]) = (0, &[]);
    let mut rest = FRAMES;
    while let Some((&side, tail)) = rest.split_first() {
        let len = usize::from(side) * usize::from(side) * 4;
        let Some(data) = tail.get(..len) else { break };
        if best.0 == 0 || i32::from(side) <= px {
            best = (i32::from(side), data);
        }
        rest = &tail[len..];
    }
    best
}

fn faint(alpha: u8) -> u32 {
    (u32::from(alpha) * u32::from(OPACITY) + 127) / 255
}

/// Biểu tượng mờ đặt sẵn trên nền đặc `bg` (R, G, B): `(cạnh, BGRX)` — cho GDI, không cần `AlphaBlend`.
#[must_use]
pub fn over(px: i32, bg: [u8; 3]) -> (i32, Vec<u8>) {
    let (side, rgba) = frame(px);
    let out = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = faint(p[3]);
            let mix =
                |c: u8, b: u8| ((u32::from(c) * a + u32::from(b) * (255 - a) + 127) / 255) as u8;
            [mix(p[2], bg[2]), mix(p[1], bg[1]), mix(p[0], bg[0]), 255]
        })
        .collect();
    (side, out)
}

/// Biểu tượng mờ, alpha nhân sẵn: `(cạnh, BGRA)` — cho Direct2D.
#[must_use]
pub fn premultiplied(px: i32) -> (i32, Vec<u8>) {
    let (side, rgba) = frame(px);
    let out = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = faint(p[3]);
            let mul = |c: u8| ((u32::from(c) * a + 127) / 255) as u8;
            [mul(p[2]), mul(p[1]), mul(p[0]), a as u8]
        })
        .collect();
    (side, out)
}

#[cfg(windows)]
mod win {
    use super::{over, premultiplied, SIZE};
    use crate::render::{upload, TilePixels};
    use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
    };
    use windows::Win32::Graphics::Gdi::{
        SetDIBitsToDevice, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HDC,
    };

    fn side_px(dpi: i32) -> i32 {
        (SIZE * dpi + 48) / 96
    }

    /// Vẽ bằng GDI: ô [`SIZE`] DIP có góc trên-trái `(x, y)` (điểm ảnh), trên nền đặc `bg` (R, G, B).
    ///
    /// # Safety
    /// `hdc` hợp lệ.
    pub unsafe fn draw_gdi(hdc: HDC, x: i32, y: i32, dpi: i32, bg: [u8; 3]) {
        let want = side_px(dpi);
        let (side, bgrx) = over(want, bg);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let inset = (want - side) / 2;
        SetDIBitsToDevice(
            hdc,
            x + inset,
            y + inset,
            side as u32,
            side as u32,
            0,
            0,
            0,
            side as u32,
            bgrx.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        );
    }

    /// Vẽ bằng Direct2D (giữa `BeginDraw`/`EndDraw`): ô [`SIZE`] DIP có góc trên-trái `(x, y)` DIP, bám lưới điểm ảnh.
    ///
    /// # Safety
    /// `rt` đang giữa `BeginDraw`/`EndDraw` với DPI là `dpi`.
    pub unsafe fn draw_d2d(rt: &ID2D1DCRenderTarget, x: f32, y: f32, dpi: i32) {
        let want = side_px(dpi);
        let (side, data) = premultiplied(want);
        let Some(bmp) = upload(rt, TilePixels::new(side as u32, side as u32, data).as_ref()) else {
            return;
        };
        let scale = dpi as f32 / 96.0;
        let inset = ((want - side) / 2) as f32;
        let left = ((x * scale).round() + inset) / scale;
        let top = ((y * scale).round() + inset) / scale;
        rt.DrawBitmap(
            &bmp,
            Some(&D2D_RECT_F {
                left,
                top,
                right: left + side as f32 / scale,
                bottom: top + side as f32 / scale,
            }),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            None,
        );
    }
}

#[cfg(windows)]
pub use win::{draw_d2d, draw_gdi};

#[cfg(test)]
mod tests {
    use super::*;

    /// Dương: 100/125/150/175/200/250/300 % đều có khung đúng cỡ. Biên: nhỏ hơn / lớn hơn mọi khung.
    #[test]
    fn brand1_du_khung_cho_moi_ti_le_man_hinh() {
        for px in [16, 20, 24, 28, 32, 40, 48] {
            let (side, data) = frame(px);
            assert_eq!(side, px);
            assert_eq!(data.len(), (px * px * 4) as usize);
        }
        assert_eq!(frame(0).0, 16);
        assert_eq!(frame(18).0, 16);
        assert_eq!(frame(64).0, 48);
    }

    /// Góc trong suốt giữ nguyên nền; thân biểu tượng mờ hơn bản gốc nhưng vẫn khác nền (sáng và tối).
    #[test]
    fn brand1_mo_nhung_van_nhan_ra() {
        for bg in [[250u8, 249, 248], [30, 32, 38], [43, 46, 56]] {
            let (side, px) = over(32, bg);
            assert_eq!(&px[..4], &[bg[2], bg[1], bg[0], 255], "góc = nền");
            let (_, src) = frame(32);
            // Mép trái giữa chiều cao: nền đỏ của biểu tượng.
            let i = ((side / 2 * side + 4) * 4) as usize;
            assert_eq!(src[i + 3], 255);
            let got = [px[i + 2], px[i + 1], px[i]];
            let far = |a: [u8; 3], b: [u8; 3]| {
                (0..3)
                    .map(|k| u32::from(a[k].abs_diff(b[k])))
                    .max()
                    .unwrap_or(0)
            };
            let full = [src[i], src[i + 1], src[i + 2]];
            assert!(far(got, bg) >= 40, "phải nhận ra trên nền {bg:?}: {got:?}");
            assert!(far(got, full) >= 40, "phải mờ hơn bản gốc: {got:?}");
        }
    }

    /// Alpha nhân sẵn: không kênh màu nào vượt alpha (Direct2D yêu cầu).
    #[test]
    fn brand1_alpha_nhan_san_hop_le() {
        let (_, px) = premultiplied(24);
        assert!(px
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[3] <= OPACITY && p[..3].iter().all(|c| *c <= p[3])));
        assert!(px.as_chunks::<4>().0.iter().any(|p| p[3] == OPACITY));
    }
}
