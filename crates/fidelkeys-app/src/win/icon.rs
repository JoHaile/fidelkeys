//! Tray icons drawn at runtime: a coloured circle with a letter, one per
//! mode. No image files are shipped or loaded.
//!
//! - English: grey circle, "A"
//! - Phonetic (SERA): green circle, "ሰ"
//! - Power Ge'ez: amber circle, "ግ"
//!
//! Each icon is rendered at 4× the target size and box-filtered down, with a
//! real 8-bit alpha channel for the circle edge. That keeps the glyph and the
//! rounded edge smooth at every DPI instead of the hard one-bit circle the old
//! GDI-only code produced.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW,
    SelectObject, SetBkMode, SetTextColor, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO,
    BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_BOLD, HGDIOBJ, OUT_DEFAULT_PRECIS, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, GetSystemMetrics, ICONINFO, HICON, SM_CXSMICON, SM_CYSMICON,
};

use super::{pcwstr, wide};
use crate::session::Mode;

/// Supersampling factor: each final pixel averages this many samples per axis.
const SUPERSAMPLE: i32 = 4;

/// The three tray icons, one for each mode.
pub struct Icons {
    english: HICON,
    sera: HICON,
    power: HICON,
}

impl Icons {
    /// Draw all three icons at the system's small-icon size.
    pub fn create_all() -> Result<Self, String> {
        let size = small_icon_size();
        Ok(Self {
            // Colour values are COLORREF = 0x00BBGGRR.
            english: draw_icon("A", 0x0060_6060, size)?, // RGB(96, 96, 96) grey
            sera: draw_icon("ሰ", 0x003D_8015, size)?,    // RGB(21, 128, 61) green
            power: draw_icon("ግ", 0x0009_53B4, size)?,   // RGB(180, 83, 9) amber
        })
    }

    pub fn for_mode(&self, mode: Mode) -> HICON {
        match mode {
            Mode::English => self.english,
            Mode::Sera => self.sera,
            Mode::Power => self.power,
        }
    }

    /// Free the icon handles (call once, on shutdown).
    pub fn destroy(self) {
        for icon in [self.english, self.sera, self.power] {
            unsafe {
                let _ = DestroyIcon(icon);
            }
        }
    }
}

fn small_icon_size() -> i32 {
    let width = unsafe { GetSystemMetrics(SM_CXSMICON) };
    let height = unsafe { GetSystemMetrics(SM_CYSMICON) };
    if (8..=64).contains(&width) && (8..=64).contains(&height) {
        width.min(height)
    } else {
        16
    }
}

/// Rasterise the white glyph on black at `size * SUPERSAMPLE` and return one
/// 8-bit coverage value per supersampled pixel (row-major).
fn glyph_coverage(glyph: &str, size: i32) -> Result<Vec<u8>, String> {
    let s = size * SUPERSAMPLE;
    unsafe {
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = s;
        bmi.bmiHeader.biHeight = -s; // negative height = top-down rows
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut bits: *mut c_void = null_mut();
        let color = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).map_err(|e| {
            format!("Could not create a tray icon bitmap (error 0x{:08X}).", e.code().0)
        })?;
        if bits.is_null() {
            let _ = DeleteObject(HGDIOBJ(color.0));
            return Err("Could not access the tray icon bitmap.".to_string());
        }

        let dc = CreateCompatibleDC(None);
        let old_bitmap = SelectObject(dc, HGDIOBJ(color.0));

        // Ebrima ships with Windows 10/11 and covers both Latin and Ethiopic.
        // Same 3/4 em ratio as before, applied to the supersampled size.
        let family = wide("Ebrima");
        let font = CreateFontW(
            -((s * 3) / 4),
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            0,
            pcwstr(&family),
        );
        let old_font = SelectObject(dc, HGDIOBJ(font.0));
        let _ = SetBkMode(dc, TRANSPARENT);
        let _ = SetTextColor(dc, COLORREF(0x00FF_FFFF)); // white
        let mut text: Vec<u16> = glyph.encode_utf16().collect();
        let mut rect = windows::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: s,
            bottom: s,
        };
        let _ = DrawTextW(
            dc,
            &mut text,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(dc, old_font);
        let _ = DeleteObject(HGDIOBJ(font.0));
        SelectObject(dc, old_bitmap);
        let _ = DeleteDC(dc);

        let pixels = std::slice::from_raw_parts(bits as *const u8, (s * s * 4) as usize);
        let mut coverage = vec![0u8; (s * s) as usize];
        for (i, out) in coverage.iter_mut().enumerate() {
            let p = &pixels[i * 4..i * 4 + 4];
            // The glyph is white on black, so the green channel is the
            // antialiasing coverage.
            *out = p[1].max(p[0]).max(p[2]);
        }
        let _ = DeleteObject(HGDIOBJ(color.0));
        Ok(coverage)
    }
}

fn draw_icon(glyph: &str, background: u32, size: i32) -> Result<HICON, String> {
    let s = size * SUPERSAMPLE;
    let coverage = glyph_coverage(glyph, size)?;

    // COLORREF is 0x00BBGGRR.
    let bg_r = (background & 0xFF) as f32;
    let bg_g = ((background >> 8) & 0xFF) as f32;
    let bg_b = ((background >> 16) & 0xFF) as f32;

    let center = s as f32 / 2.0;
    // Inset by a third of a final pixel so antialiased edges never clip.
    let radius = s as f32 / 2.0 - 1.3;
    let radius_sq = radius * radius;
    let ss = SUPERSAMPLE as f32;

    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for fy in 0..size {
        for fx in 0..size {
            let mut r = 0.0f32;
            let mut g = 0.0f32;
            let mut b = 0.0f32;
            let mut inside = 0.0f32;
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let x = fx * SUPERSAMPLE + sx;
                    let y = fy * SUPERSAMPLE + sy;
                    let dx = x as f32 + 0.5 - center;
                    let dy = y as f32 + 0.5 - center;
                    if dx * dx + dy * dy <= radius_sq {
                        inside += 1.0;
                        let t = coverage[(y * s + x) as usize] as f32 / 255.0;
                        r += bg_r + (255.0 - bg_r) * t;
                        g += bg_g + (255.0 - bg_g) * t;
                        b += bg_b + (255.0 - bg_b) * t;
                    }
                }
            }
            let idx = ((fy * size + fx) * 4) as usize;
            if inside > 0.0 {
                rgba[idx] = (b / inside).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g / inside).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (r / inside).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = ((inside / (ss * ss)) * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    unsafe {
        // Final 32-bit DIB that becomes the icon's colour bitmap.
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size;
        // Positive height: bottom-up DIB, the layout CreateIconIndirect expects.
        bmi.bmiHeader.biHeight = size;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut bits: *mut c_void = null_mut();
        let color = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).map_err(|e| {
            format!("Could not create a tray icon bitmap (error 0x{:08X}).", e.code().0)
        })?;
        if bits.is_null() {
            let _ = DeleteObject(HGDIOBJ(color.0));
            return Err("Could not access the tray icon bitmap.".to_string());
        }
        // `rgba` is top-down; copy it row by row into the bottom-up bitmap.
        let row_bytes = size as usize * 4;
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, rgba.len());
        for y in 0..size as usize {
            let src_row = &rgba[y * row_bytes..(y + 1) * row_bytes];
            let dst_row = (size as usize - 1 - y) * row_bytes;
            dst[dst_row..dst_row + row_bytes].copy_from_slice(src_row);
        }

        // Matching monochrome AND mask (1 = transparent) for fully transparent
        // pixels, also bottom-up, so the icon is right on classic renderers too.
        let mask_stride = (((size as usize) + 15) / 16) * 2; // WORD-aligned rows
        let mut mask_bits = vec![0u8; mask_stride * size as usize];
        for y in 0..size as usize {
            for x in 0..size as usize {
                if rgba[(y * size as usize + x) * 4 + 3] == 0 {
                    let dst_row = size as usize - 1 - y;
                    mask_bits[dst_row * mask_stride + x / 8] |= 0x80 >> (x % 8);
                }
            }
        }
        let mask = CreateBitmap(size, size, 1, 1, Some(mask_bits.as_ptr() as *const c_void));
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&info);
        // CreateIconIndirect copies the bitmaps, so ours can be deleted now.
        let _ = DeleteObject(HGDIOBJ(mask.0));
        let _ = DeleteObject(HGDIOBJ(color.0));
        icon.map_err(|e| format!("Could not create a tray icon (error 0x{:08X}).", e.code().0))
    }
}
