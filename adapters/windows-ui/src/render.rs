// SPDX-License-Identifier: GPL-3.0-or-later
//! E210 — dựng ô emoji màu ra điểm ảnh, ngoài lần vẽ.
//!
//! Đo (Windows 11, bản release): đích vẽ GPU 6–8 ms/emoji + 65–90 ms khởi tạo; phần mềm ~5 ms + 4–14 ms; 4 luồng
//! phần mềm ~2 ms/emoji ⇒ dùng đích phần mềm.

use crate::sys::{lazy_d2d1_create_factory, lazy_dwrite_create_factory};
use crate::tiles::{TileCache, TileKey, TileSpec};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1SolidColorBrush,
    D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, D2D1_BITMAP_PROPERTIES,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Màu chữ của emoji đơn sắc (không có bản màu) — cùng màu chữ của hai bảng.
const TEXT: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 238.0 / 255.0,
    g: 241.0 / 255.0,
    b: 246.0 / 255.0,
    a: 1.0,
};

const PIXEL_FORMAT: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
    format: DXGI_FORMAT_B8G8R8A8_UNORM,
    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
};

/// Đích vẽ DC phần mềm (khởi tạo nhanh, không giữ thiết bị GPU trong tiến trình chủ).
pub fn software_dc_target() -> Option<ID2D1DCRenderTarget> {
    let props = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
        pixelFormat: PIXEL_FORMAT,
        dpiX: 96.0,
        dpiY: 96.0,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    // SAFETY: factory hợp lệ, props sống qua lời gọi.
    unsafe {
        lazy_d2d1_create_factory()?
            .CreateDCRenderTarget(&props)
            .ok()
    }
}

/// Điểm ảnh BGRA (alpha nhân sẵn) của một ô.
pub struct TilePixels {
    w: u32,
    h: u32,
    data: Vec<u8>,
}

impl TilePixels {
    /// Ảnh dựng sẵn; `None` nếu `data` không đúng `w × h × 4` byte.
    #[must_use]
    pub fn new(w: u32, h: u32, data: Vec<u8>) -> Option<Self> {
        (w > 0 && data.len() == w as usize * h as usize * 4).then_some(Self { w, h, data })
    }
}

struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *const u8,
    w: u32,
    h: u32,
}

impl Dib {
    fn new(w: u32, h: u32) -> Option<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: i32::try_from(w).ok()?,
                biHeight: -i32::try_from(h).ok()?,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: tham số hợp lệ; lỗi tạo DIB thì trả DC ngay.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return None;
            }
            let mut bits = std::ptr::null_mut();
            match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bmp) if !bits.is_null() => Some(Self {
                    dc,
                    bmp,
                    old: SelectObject(dc, bmp.into()),
                    bits: bits.cast(),
                    w,
                    h,
                }),
                _ => {
                    let _ = DeleteDC(dc);
                    None
                }
            }
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        // SAFETY: handle do chính Dib tạo, giải phóng đúng một lần.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Bộ dựng ô cho MỘT luồng ở một DPI.
pub struct TileRenderer {
    dpi: u32,
    rt: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    dwrite: IDWriteFactory,
    formats: HashMap<TileSpec, IDWriteTextFormat>,
    dib: Option<Dib>,
}

impl TileRenderer {
    /// `None` khi máy không có D2D/DirectWrite.
    #[must_use]
    pub fn new(dpi: u32) -> Option<Self> {
        let rt = software_dc_target()?;
        // SAFETY: rt vừa tạo.
        let brush = unsafe { rt.CreateSolidColorBrush(&TEXT, None).ok()? };
        Some(Self {
            dpi,
            rt,
            brush,
            dwrite: lazy_dwrite_create_factory()?,
            formats: HashMap::new(),
            dib: None,
        })
    }

    /// DPI của bộ dựng.
    #[must_use]
    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    fn format(&mut self, spec: TileSpec) -> Option<IDWriteTextFormat> {
        if let Some(f) = self.formats.get(&spec) {
            return Some(f.clone());
        }
        // SAFETY: chuỗi tĩnh, factory hợp lệ.
        let f = unsafe {
            let f = self
                .dwrite
                .CreateTextFormat(
                    w!("Segoe UI Emoji"),
                    None,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    f32::from(spec.font),
                    w!(""),
                )
                .ok()?;
            let _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            f
        };
        self.formats.insert(spec, f.clone());
        Some(f)
    }

    /// Dựng một ô.
    pub fn render(&mut self, key: &TileKey) -> Option<TilePixels> {
        let (w, h) = key.spec.px(self.dpi);
        let format = self.format(key.spec)?;
        if !self.dib.as_ref().is_some_and(|d| d.w == w && d.h == h) {
            self.dib = Some(Dib::new(w, h)?);
        }
        let dib = self.dib.as_ref()?;
        let text: Vec<u16> = key.glyph.encode_utf16().collect();
        let bounds = RECT {
            left: 0,
            top: 0,
            right: w as i32,
            bottom: h as i32,
        };
        // SAFETY: dib sống suốt lời gọi, vùng nhớ đúng w*h*4 byte; GdiFlush trước khi đọc điểm ảnh.
        unsafe {
            self.rt.BindDC(dib.dc, &bounds).ok()?;
            self.rt.SetDpi(self.dpi as f32, self.dpi as f32);
            self.rt
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F::default()));
            self.rt.DrawText(
                &text,
                &format,
                &D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: f32::from(key.spec.w),
                    bottom: f32::from(key.spec.h),
                },
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            self.rt.EndDraw(None, None).ok()?;
            let _ = GdiFlush();
            let data = std::slice::from_raw_parts(dib.bits, w as usize * h as usize * 4).to_vec();
            Some(TilePixels { w, h, data })
        }
    }
}

/// Ô trong kho: ảnh D2D của đích vẽ, hoặc `None` = máy không dựng được (bảng tự vẽ chữ thường).
pub type Tile = Option<ID2D1Bitmap>;

/// Đưa điểm ảnh thành ảnh của `rt`.
pub fn upload(rt: &ID2D1DCRenderTarget, px: Option<&TilePixels>) -> Tile {
    let px = px?;
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: PIXEL_FORMAT,
        dpiX: 96.0,
        dpiY: 96.0,
    };
    // SAFETY: data dài đúng w*h*4, pitch = w*4.
    unsafe {
        rt.CreateBitmap(
            D2D_SIZE_U {
                width: px.w,
                height: px.h,
            },
            Some(px.data.as_ptr().cast()),
            px.w * 4,
            &props,
        )
        .ok()
    }
}

/// Dán ô `key` vào `cell` (gọi giữa `BeginDraw`/`EndDraw`): có sẵn ⇒ ảnh, bám đúng lưới điểm ảnh (không nhoè ở 125 %);
/// chưa có ⇒ khung mờ `placeholder`. Không bao giờ dựng emoji ở đây (EMO-01).
///
/// # Safety
/// `rt` đang giữa `BeginDraw`/`EndDraw`, `placeholder`/`text` thuộc `rt`.
pub unsafe fn draw_tile(
    rt: &ID2D1DCRenderTarget,
    cache: &mut TileCache<Tile>,
    key: &TileKey,
    cell: &D2D_RECT_F,
    placeholder: &ID2D1SolidColorBrush,
    text: (&IDWriteTextFormat, &ID2D1SolidColorBrush),
) {
    let dpi = cache.dpi();
    match cache.get(key) {
        Some(Some(bmp)) => {
            let scale = dpi as f32 / 96.0;
            let (w, h) = key.spec.px(dpi);
            let left = (cell.left * scale).round() / scale;
            let top = (cell.top * scale).round() / scale;
            rt.DrawBitmap(
                bmp,
                Some(&D2D_RECT_F {
                    left,
                    top,
                    right: left + w as f32 / scale,
                    bottom: top + h as f32 / scale,
                }),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
            );
        }
        Some(None) => {
            let u: Vec<u16> = key.glyph.encode_utf16().collect();
            rt.DrawText(
                &u,
                text.0,
                cell,
                text.1,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        None => {
            let (cx, cy) = (
                (cell.left + cell.right) / 2.0,
                (cell.top + cell.bottom) / 2.0,
            );
            let r = f32::from(key.spec.font) * 0.45;
            rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - r,
                        top: cy - r,
                        right: cx + r,
                        bottom: cy + r,
                    },
                    radiusX: 5.0,
                    radiusY: 5.0,
                },
                placeholder,
            );
        }
    }
}

/// Dựng ô ngay trên luồng gọi trong khoảng `budget` (ít nhất một ô). Dùng trong tiến trình ứng dụng chủ (TSF):
/// không tạo luồng riêng trong ứng dụng của người khác.
#[derive(Default)]
pub struct SliceRenderer {
    renderer: RefCell<Option<TileRenderer>>,
}

impl SliceRenderer {
    /// Dựng lần lượt `missing`; trả số ô đã xong.
    pub fn run(
        &self,
        rt: &ID2D1DCRenderTarget,
        cache: &mut TileCache<Tile>,
        missing: &[TileKey],
        budget: Duration,
    ) -> usize {
        let started = std::time::Instant::now();
        let dpi = cache.dpi();
        let mut slot = self.renderer.borrow_mut();
        if slot.as_ref().is_none_or(|r| r.dpi() != dpi) {
            *slot = TileRenderer::new(dpi);
        }
        let mut n = 0;
        for key in missing {
            if n > 0 && started.elapsed() >= budget {
                break;
            }
            let px = slot.as_mut().and_then(|r| r.render(key));
            cache.insert(key.clone(), dpi, upload(rt, px.as_ref()));
            n += 1;
        }
        n
    }
}

#[derive(Default)]
struct PoolState {
    queue: VecDeque<TileKey>,
    busy: HashSet<TileKey>,
    done: Vec<(TileKey, u32, Option<TilePixels>)>,
    dpi: u32,
    threads: usize,
    notify: Option<(isize, u32)>,
    notified: bool,
}

#[derive(Default)]
struct PoolShared {
    state: Mutex<PoolState>,
    wake: Condvar,
}

impl PoolShared {
    fn lock(&self) -> MutexGuard<'_, PoolState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Luồng rảnh quá lâu thì tự thoát (không giữ bộ nhớ D2D khi bảng đóng).
const WORKER_IDLE: Duration = Duration::from_secs(5);

/// Nhóm luồng dựng ô cho khay: yêu cầu mới THAY hàng đợi cũ (cuộn nhanh không phải chờ trang đã lướt qua).
#[derive(Default)]
pub struct TilePool {
    shared: Arc<PoolShared>,
}

impl TilePool {
    /// Cần dựng `keys` (ưu tiên trước → sau). Có ô xong thì `hwnd` nhận `msg` (gộp nhiều ô một lần báo).
    pub fn request(&self, hwnd: HWND, msg: u32, dpi: u32, keys: Vec<TileKey>) {
        let mut st = self.shared.lock();
        if st.dpi != dpi {
            st.dpi = dpi;
            st.busy.clear();
            st.done.clear();
        }
        st.notify = Some((hwnd.0 as isize, msg));
        let queue: VecDeque<TileKey> = keys
            .into_iter()
            .filter(|k| !st.busy.contains(k) && !st.done.iter().any(|(d, _, _)| d == k))
            .collect();
        st.queue = queue;
        let max = std::thread::available_parallelism()
            .map_or(1, |n| n.get() / 2)
            .clamp(1, 4);
        while st.threads < max.min(st.queue.len()) {
            let shared = Arc::clone(&self.shared);
            let spawned = std::thread::Builder::new()
                .name("textvn-emoji".into())
                .spawn(move || worker(&shared));
            if spawned.is_err() {
                break;
            }
            st.threads += 1;
        }
        drop(st);
        self.shared.wake.notify_all();
    }

    /// Lấy ô đã xong, cất vào kho của `rt`; trả số ô.
    pub fn collect(&self, rt: &ID2D1DCRenderTarget, cache: &mut TileCache<Tile>) -> usize {
        let done = {
            let mut st = self.shared.lock();
            st.notified = false;
            std::mem::take(&mut st.done)
        };
        let n = done.len();
        for (key, dpi, px) in done {
            cache.insert(key, dpi, upload(rt, px.as_ref()));
        }
        n
    }
}

fn worker(shared: &PoolShared) {
    let mut renderer: Option<TileRenderer> = None;
    loop {
        let (key, dpi) = {
            let mut st = shared.lock();
            loop {
                if let Some(k) = st.queue.pop_front() {
                    st.busy.insert(k.clone());
                    break (k, st.dpi);
                }
                let (g, timeout) = shared
                    .wake
                    .wait_timeout(st, WORKER_IDLE)
                    .unwrap_or_else(PoisonError::into_inner);
                st = g;
                if timeout.timed_out() && st.queue.is_empty() {
                    st.threads -= 1;
                    return;
                }
            }
        };
        if renderer.as_ref().is_none_or(|r| r.dpi() != dpi) {
            renderer = TileRenderer::new(dpi);
        }
        let px = renderer.as_mut().and_then(|r| r.render(&key));
        let notify = {
            let mut st = shared.lock();
            if st.dpi != dpi {
                continue;
            }
            st.busy.remove(&key);
            st.done.push((key, dpi, px));
            if st.notified {
                None
            } else {
                st.notified = true;
                st.notify
            }
        };
        if let Some((hwnd, msg)) = notify {
            // SAFETY: hwnd chỉ dùng để gửi tin; cửa sổ đã huỷ thì PostMessageW trả lỗi.
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd as *mut core::ffi::c_void)),
                    msg,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Emoji thật: ô có màu, nền trong suốt; hai DPI ra đúng cỡ.
    #[test]
    fn e210_dung_o_emoji_mau_nen_trong_suot() {
        let spec = TileSpec {
            font: 22,
            w: 35,
            h: 38,
        };
        for dpi in [96, 192] {
            let Some(mut r) = TileRenderer::new(dpi) else {
                eprintln!("BO QUA: may khong co D2D");
                return;
            };
            let px = r.render(&TileKey::new("🔥", spec)).expect("tile");
            assert_eq!((px.w, px.h), spec.px(dpi));
            let mut it = (3..px.data.len()).step_by(4);
            assert_eq!(px.data[3], 0, "góc ô phải trong suốt");
            assert!(it.any(|i| px.data[i] > 200), "ô không được rỗng");
        }
    }
}
