//! The control panel's drawing layer, built on Direct2D and DirectWrite.
//!
//! Shapes are antialiased by Direct2D, text is shaped and rasterized by
//! DirectWrite with ClearType, and borders are true strokes whose thickness
//! follows the display DPI. The API mirrors the old GDI painter (rectangles,
//! rounded rectangles, text, paragraphs and clips) so the page code stays
//! layout-only and testable.
//!
//! `Gfx` owns the long-lived Direct2D/DirectWrite resources for the panel
//! window; [`Painter`] borrows it for one paint pass.

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{BOOL, D2DERR_RECREATE_TARGET, HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U, D2D_POINT_2F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1Layer, ID2D1SolidColorBrush,
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_NONE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteInlineObject, IDWriteTextFormat, IDWriteTextLayout,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_METRICS, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use super::theme::{self, Color, Face, FontKind, Metrics};
use crate::win::{pcwstr, wide};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub fn center_x(&self) -> i32 {
        self.x + self.w / 2
    }

    pub fn center_y(&self) -> i32 {
        self.y + self.h / 2
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    pub fn inset(&self, d: i32) -> Self {
        Self::new(self.x + d, self.y + d, self.w - 2 * d, self.h - 2 * d)
    }

    pub fn offset(&self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.w, self.h)
    }

    pub fn to_win(&self) -> RECT {
        RECT {
            left: self.x,
            top: self.y,
            right: self.right(),
            bottom: self.bottom(),
        }
    }
}

/// A rectangle in floating-point pixels, used for smooth (sub-pixel) motion.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn from_rect(r: Rect) -> Self {
        Self {
            x: r.x as f32,
            y: r.y as f32,
            w: r.w as f32,
            h: r.h as f32,
        }
    }

    fn to_d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

fn rect_f(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x as f32,
        top: r.y as f32,
        right: r.right() as f32,
        bottom: r.bottom() as f32,
    }
}

fn d2d_color(color: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((color >> 16) & 0xFF) as f32 / 255.0,
        g: ((color >> 8) & 0xFF) as f32 / 255.0,
        b: (color & 0xFF) as f32 / 255.0,
        a: ((color >> 24) & 0xFF) as f32 / 255.0,
    }
}

fn identity() -> Matrix3x2 {
    Matrix3x2 {
        M11: 1.0,
        M12: 0.0,
        M21: 0.0,
        M22: 1.0,
        M31: 0.0,
        M32: 0.0,
    }
}

fn translation(dx: f32, dy: f32) -> Matrix3x2 {
    Matrix3x2 {
        M11: 1.0,
        M12: 0.0,
        M21: 0.0,
        M22: 1.0,
        M31: dx,
        M32: dy,
    }
}

struct Formats {
    entries: Vec<(IDWriteTextFormat, IDWriteInlineObject)>,
}

impl Formats {
    fn build(dwrite: &IDWriteFactory, families: &Families, m: &Metrics) -> Option<Self> {
        let mut entries = Vec::with_capacity(theme::FONT_KINDS.len());
        for kind in theme::FONT_KINDS {
            let spec = theme::font_spec(kind);
            let family = match spec.face {
                Face::Display => families.display.as_str(),
                Face::Text => families.text.as_str(),
                Face::Ethiopic => families.ethiopic.as_str(),
                Face::Mono => families.mono.as_str(),
            };
            let locale = wide("en-us");
            let size = m.px(spec.px).max(1) as f32;
            let make = |name: &str| -> Option<(IDWriteTextFormat, IDWriteInlineObject)> {
                let family_units = wide(name);
                let format = unsafe {
                    dwrite.CreateTextFormat(
                        pcwstr(&family_units),
                        None,
                        DWRITE_FONT_WEIGHT(spec.weight as i32),
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size,
                        pcwstr(&locale),
                    )
                }
                .ok()?;
                let sign = unsafe { dwrite.CreateEllipsisTrimmingSign(&format) }.ok()?;
                Some((format, sign))
            };
            // Fall back to Segoe UI if a preferred family is missing so text
            // never silently disappears on a stripped-down Windows install.
            let entry = make(family).or_else(|| make("Segoe UI"))?;
            entries.push(entry);
        }
        Some(Self { entries })
    }
}

struct Families {
    display: String,
    text: String,
    ethiopic: String,
    mono: String,
}

fn has_family(dwrite: &IDWriteFactory, name: &str) -> bool {
    unsafe {
        let mut collection = None;
        if dwrite
            .GetSystemFontCollection(&mut collection, BOOL(0))
            .is_err()
        {
            return false;
        }
        let Some(collection) = collection else {
            return false;
        };
        let wide_name = wide(name);
        let mut index = 0u32;
        let mut exists = BOOL(0);
        collection
            .FindFamilyName(pcwstr(&wide_name), &mut index, &mut exists)
            .is_ok()
            && exists.as_bool()
    }
}

/// Long-lived Direct2D and DirectWrite resources for the panel window.
pub struct Gfx {
    factory: ID2D1Factory,
    dwrite: IDWriteFactory,
    families: Families,
    formats: Option<Formats>,
    formats_dpi: u32,
    target: Option<ID2D1HwndRenderTarget>,
    brush: Option<ID2D1SolidColorBrush>,
    layer: Option<ID2D1Layer>,
    hwnd: HWND,
    size: (u32, u32),
}

impl Gfx {
    pub fn new() -> Option<Self> {
        let factory: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }.ok()?;
        let dwrite: IDWriteFactory =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.ok()?;
        let families = Families {
            display: if has_family(&dwrite, "Segoe UI Variable Display") {
                "Segoe UI Variable Display".to_string()
            } else {
                "Segoe UI".to_string()
            },
            text: if has_family(&dwrite, "Segoe UI Variable Text") {
                "Segoe UI Variable Text".to_string()
            } else {
                "Segoe UI".to_string()
            },
            ethiopic: "Ebrima".to_string(),
            mono: if has_family(&dwrite, "Cascadia Mono") {
                "Cascadia Mono".to_string()
            } else {
                "Consolas".to_string()
            },
        };
        Some(Self {
            factory,
            dwrite,
            families,
            formats: None,
            formats_dpi: 0,
            target: None,
            brush: None,
            layer: None,
            hwnd: HWND::default(),
            size: (0, 0),
        })
    }

    /// Make sure the render target matches `hwnd`, the client size and the
    /// DPI. Returns false when Direct2D could not create a target.
    fn ensure(&mut self, hwnd: HWND, width: i32, height: i32, m: &Metrics) -> bool {
        let width = width.max(1) as u32;
        let height = height.max(1) as u32;
        if self.formats_dpi != m.dpi || self.formats.is_none() {
            if let Some(formats) = Formats::build(&self.dwrite, &self.families, m) {
                self.formats = Some(formats);
                self.formats_dpi = m.dpi;
            }
        }
        let same_window = self.hwnd == hwnd && self.target.is_some();
        if same_window && self.size == (width, height) {
            return true;
        }
        if same_window {
            if let Some(target) = &self.target {
                let size = D2D_SIZE_U { width, height };
                if unsafe { target.Resize(&size) }.is_ok() {
                    self.size = (width, height);
                    return true;
                }
            }
            self.drop_target();
        }
        match self.make_target(hwnd, width, height) {
            Ok(()) => true,
            Err(()) => {
                self.drop_target();
                false
            }
        }
    }

    fn make_target(&mut self, hwnd: HWND, width: u32, height: u32) -> Result<(), ()> {
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U { width, height },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let target = unsafe { self.factory.CreateHwndRenderTarget(&props, &hwnd_props) }
            .map_err(|_| ())?;
        unsafe {
            let _ = target.SetDpi(96.0, 96.0);
        }
        let brush = unsafe {
            target
                .CreateSolidColorBrush(&d2d_color(theme::TEXT), None)
                .map_err(|_| ())?
        };
        let layer = unsafe { target.CreateLayer(None) }.map_err(|_| ())?;
        self.target = Some(target);
        self.brush = Some(brush);
        self.layer = Some(layer);
        self.hwnd = hwnd;
        self.size = (width, height);
        Ok(())
    }

    fn drop_target(&mut self) {
        self.target = None;
        self.brush = None;
        self.layer = None;
        self.hwnd = HWND::default();
        self.size = (0, 0);
    }

    fn begin(&self) -> bool {
        let Some(target) = &self.target else {
            return false;
        };
        let bg = d2d_color(theme::BG);
        unsafe {
            target.BeginDraw();
            let _ = target.Clear(Some(&bg));
            let _ = target.SetTransform(&identity());
        }
        true
    }

    /// Finish the frame. Returns true when the target was lost and the window
    /// should be repainted (so the next pass recreates it).
    fn end(&mut self) -> bool {
        let Some(target) = &self.target else {
            return false;
        };
        match unsafe { target.EndDraw(None, None) } {
            Ok(()) => false,
            Err(error) => {
                self.drop_target();
                error.code() == D2DERR_RECREATE_TARGET
            }
        }
    }

    fn format(&self, kind: FontKind) -> Option<(&IDWriteTextFormat, &IDWriteInlineObject)> {
        let entries = &self.formats.as_ref()?.entries;
        let (format, sign) = entries.get(kind.index())?;
        Some((format, sign))
    }
}

/// One paint pass over the panel window.
pub struct Painter<'a> {
    pub m: Metrics,
    gfx: &'a mut Gfx,
    clip_depth: i32,
}

impl<'a> Painter<'a> {
    pub fn new(gfx: &'a mut Gfx, m: Metrics) -> Self {
        Self {
            m,
            gfx,
            clip_depth: 0,
        }
    }

    fn set_color(&mut self, color: Color) {
        if let Some(brush) = &self.gfx.brush {
            unsafe {
                let _ = brush.SetColor(&d2d_color(color));
            }
        }
    }

    /// Fill a plain rectangle with crisp edges.
    pub fn fill(&mut self, r: Rect, color: Color) {
        self.fill_f(RectF::from_rect(r), color);
    }

    /// Fill a floating-point rectangle (used by animated elements).
    pub fn fill_f(&mut self, r: RectF, color: Color) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        self.set_color(color);
        let rect = r.to_d2d();
        if let (Some(target), Some(brush)) = (self.gfx.target.as_ref(), self.gfx.brush.as_ref()) {
            unsafe {
                let _ = target.FillRectangle(&rect, brush);
            }
        }
    }

    /// Fill a rounded rectangle. `radius` is in physical pixels.
    pub fn round(&mut self, r: Rect, radius: i32, color: Color) {
        self.round_f(RectF::from_rect(r), radius as f32, color);
    }

    /// Fill a rounded rectangle with a floating-point position and radius.
    pub fn round_f(&mut self, r: RectF, radius: f32, color: Color) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        if radius <= 0.0 {
            self.fill_f(r, color);
            return;
        }
        self.set_color(color);
        let shape = D2D1_ROUNDED_RECT {
            rect: r.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        if let (Some(target), Some(brush)) = (self.gfx.target.as_ref(), self.gfx.brush.as_ref()) {
            unsafe {
                let _ = target.FillRoundedRectangle(&shape, brush);
            }
        }
    }

    /// Stroke a rounded rectangle outline with its centre line on `r`.
    pub fn stroke_round_f(&mut self, r: RectF, radius: f32, color: Color, width: f32) {
        if r.w <= 0.0 || r.h <= 0.0 || width <= 0.0 {
            return;
        }
        let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        self.set_color(color);
        let shape = D2D1_ROUNDED_RECT {
            rect: r.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        if let (Some(target), Some(brush)) = (self.gfx.target.as_ref(), self.gfx.brush.as_ref()) {
            unsafe {
                let _ = target.DrawRoundedRectangle(&shape, brush, width, None);
            }
        }
    }

    /// A rounded rectangle with a filled body and a stroked 1-DIP (minimum)
    /// border drawn just inside its outer edge.
    pub fn outlined(&mut self, r: Rect, radius: i32, fill_color: Color, border: Color) {
        let radius_f = radius as f32;
        self.round_f(RectF::from_rect(r), radius_f, fill_color);
        let width = (self.m.px(1) as f32).max(1.0);
        if r.w as f32 <= width || r.h as f32 <= width {
            return;
        }
        let half = width / 2.0;
        let inside = RectF::new(
            r.x as f32 + half,
            r.y as f32 + half,
            r.w as f32 - width,
            r.h as f32 - width,
        );
        self.stroke_round_f(inside, (radius_f - half).max(0.0), border, width);
    }

    /// A rounded outline drawn on the outer edge of `r` (no fill).
    pub fn ring(&mut self, r: Rect, radius: i32, color: Color, width_px: i32) {
        let width = (self.m.px(width_px) as f32).max(1.0);
        let half = width / 2.0;
        let outer = r.inset(-width_px);
        let inside = RectF::new(
            outer.x as f32 + half,
            outer.y as f32 + half,
            outer.w as f32 - width,
            outer.h as f32 - width,
        );
        self.stroke_round_f(inside, (radius as f32 + width_px as f32 - half).max(0.0), color, width);
    }

    /// Horizontal hairline, at least one physical pixel tall.
    pub fn hairline(&mut self, x: i32, y: i32, w: i32, color: Color) {
        let thickness = self.m.px(1).max(1);
        self.fill(Rect::new(x, y, w, thickness), color);
    }

    /// Clip everything drawn until [`Painter::restore_clip`] to `r`.
    pub fn clip(&mut self, r: Rect) -> i32 {
        let saved = self.clip_depth;
        if let Some(target) = &self.gfx.target {
            let rect = rect_f(r);
            unsafe {
                let _ = target.PushAxisAlignedClip(&rect, D2D1_ANTIALIAS_MODE_ALIASED);
            }
        }
        self.clip_depth += 1;
        saved
    }

    pub fn restore_clip(&mut self, saved: i32) {
        while self.clip_depth > saved {
            if let Some(target) = &self.gfx.target {
                unsafe {
                    target.PopAxisAlignedClip();
                }
            }
            self.clip_depth -= 1;
        }
    }

    /// Draw everything until [`Painter::pop_layer`] with the given opacity,
    /// clipped to `bounds`.
    pub fn push_layer(&mut self, bounds: Rect, opacity: f32) {
        let opacity = opacity.clamp(0.0, 1.0);
        let mut params = D2D1_LAYER_PARAMETERS::default();
        params.contentBounds = rect_f(bounds);
        params.maskAntialiasMode = D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
        params.maskTransform = identity();
        params.opacity = opacity;
        params.layerOptions = D2D1_LAYER_OPTIONS_NONE;
        if let (Some(target), Some(layer)) = (self.gfx.target.as_ref(), self.gfx.layer.as_ref()) {
            unsafe {
                let _ = target.PushLayer(&params, layer);
            }
        }
    }

    pub fn pop_layer(&mut self) {
        if let Some(target) = &self.gfx.target {
            unsafe {
                target.PopLayer();
            }
        }
    }

    /// Translate everything drawn afterwards (used for page slide-in).
    pub fn set_translate(&mut self, dx: f32, dy: f32) {
        if let Some(target) = &self.gfx.target {
            let transform = if dx == 0.0 && dy == 0.0 {
                identity()
            } else {
                translation(dx, dy)
            };
            unsafe {
                let _ = target.SetTransform(&transform);
            }
        }
    }

    fn single_layout(
        &self,
        text: &str,
        font: FontKind,
        width: f32,
        with_ellipsis: bool,
    ) -> Option<IDWriteTextLayout> {
        let (format, sign) = self.gfx.format(font)?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let layout = unsafe {
            self.gfx
                .dwrite
                .CreateTextLayout(&units, format, width.max(1.0), 100000.0)
        }
        .ok()?;
        unsafe {
            let _ = layout.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let _ = layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
            if with_ellipsis {
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                let _ = layout.SetTrimming(&trimming, sign);
            }
        }
        Some(layout)
    }

    /// Single line of text, vertically centred in `r`.
    pub fn text(&mut self, r: Rect, text: &str, font: FontKind, color: Color, align: Align) -> i32 {
        if text.is_empty() || r.w <= 0 || r.h <= 0 {
            return 0;
        }
        let Some(layout) = self.single_layout(text, font, r.w as f32, true) else {
            return 0;
        };
        let dw_align = match align {
            Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.SetTextAlignment(dw_align);
            // The layout box is very tall so nothing wraps; keep the line at
            // the top of it (the paragraph alignment default) and place the
            // origin ourselves below.
            let _ = layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
            let _ = layout.GetMetrics(&mut metrics);
        }
        self.set_color(color);
        if let (Some(target), Some(brush)) = (self.gfx.target.as_ref(), self.gfx.brush.as_ref()) {
            // Vertically centre the single line inside `r`, matching the
            // layout contract the pages were written against.
            let ty = r.y as f32 + ((r.h as f32 - metrics.height) / 2.0).max(0.0);
            let origin = D2D_POINT_2F {
                x: r.x as f32,
                y: ty,
            };
            unsafe {
                target.DrawTextLayout(origin, &layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
        }
        metrics.height.round() as i32
    }

    fn paragraph_layout(&self, text: &str, font: FontKind, width: f32) -> Option<IDWriteTextLayout> {
        let (format, _) = self.gfx.format(font)?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let layout = unsafe {
            self.gfx
                .dwrite
                .CreateTextLayout(&units, format, width.max(1.0), 100000.0)
        }
        .ok()?;
        unsafe {
            let _ = layout.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
            let _ = layout.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
            let _ = layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
        }
        Some(layout)
    }

    /// Word-wrapped paragraph starting at the top of `r`. Returns the height
    /// the text actually used.
    pub fn paragraph(&mut self, r: Rect, text: &str, font: FontKind, color: Color) -> i32 {
        if text.is_empty() || r.w <= 0 {
            return 0;
        }
        let Some(layout) = self.paragraph_layout(text, font, r.w as f32) else {
            return 0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.GetMetrics(&mut metrics);
        }
        self.set_color(color);
        if let (Some(target), Some(brush)) = (self.gfx.target.as_ref(), self.gfx.brush.as_ref()) {
            let origin = D2D_POINT_2F {
                x: r.x as f32,
                y: r.y as f32,
            };
            unsafe {
                target.DrawTextLayout(origin, &layout, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
        }
        metrics.height.round() as i32
    }

    /// Height a word-wrapped paragraph would use in `width` pixels.
    pub fn paragraph_height(&mut self, width: i32, text: &str, font: FontKind) -> i32 {
        if text.is_empty() || width <= 0 {
            return 0;
        }
        let Some(layout) = self.paragraph_layout(text, font, width as f32) else {
            return 0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.GetMetrics(&mut metrics);
        }
        metrics.height.round() as i32
    }

    /// Width of `text` in physical pixels at the given font.
    pub fn text_width(&mut self, text: &str, font: FontKind) -> i32 {
        if text.is_empty() {
            return 0;
        }
        let Some(layout) = self.single_layout(text, font, 100000.0, false) else {
            return 0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.GetMetrics(&mut metrics);
        }
        metrics.widthIncludingTrailingWhitespace.ceil() as i32
    }

    /// Height of one line at the given font.
    pub fn line_height(&mut self, font: FontKind) -> i32 {
        let Some(layout) = self.single_layout("Ag", font, 100000.0, false) else {
            return self.m.px(16);
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.GetMetrics(&mut metrics);
        }
        metrics.height.ceil() as i32
    }
}

/// Paint into the panel window with the Direct2D layer. Returns `(repaint)`
/// where `repaint` means the render target was lost and should be recreated.
pub fn paint_window(
    gfx_slot: &mut Option<Gfx>,
    hwnd: HWND,
    width: i32,
    height: i32,
    m: Metrics,
    draw: impl FnOnce(&mut Painter<'_>),
) -> (bool, bool, bool) {
    if gfx_slot.is_none() {
        *gfx_slot = Gfx::new();
    }
    let Some(gfx) = gfx_slot.as_mut() else {
        return (false, false, true);
    };
    if !gfx.ensure(hwnd, width, height, &m) {
        return (false, false, true);
    }
    if !gfx.begin() {
        return (false, false, true);
    }
    {
        let mut painter = Painter::new(gfx, m);
        draw(&mut painter);
    }
    let repaint = gfx.end();
    (true, repaint, false)
}

