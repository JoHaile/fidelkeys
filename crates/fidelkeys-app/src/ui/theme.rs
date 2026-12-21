//! Dark theme: colours, metrics and font recipes for the control panel.
//!
//! Colours are `0xAARRGGBB` values (`Color`) consumed by the Direct2D painter.
//! Every size is in logical pixels at 96 dpi and scaled through
//! [`Metrics::px`], so the panel is the same physical size at 100 %, 125 %,
//! 150 % and 200 % display scaling.

pub type Color = u32;

/// Build an opaque colour from 8-bit RGB channels.
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

// Window surfaces.
pub const BG: Color = rgb(20, 21, 24);
pub const SIDEBAR: Color = rgb(14, 15, 18);
pub const CARD: Color = rgb(27, 29, 33);
pub const CARD_RAISED: Color = rgb(35, 38, 44);
pub const CONTROL: Color = rgb(39, 42, 49);
pub const CONTROL_HOVER: Color = rgb(50, 54, 63);
pub const CONTROL_ACTIVE: Color = rgb(60, 65, 76);
pub const BORDER: Color = rgb(56, 61, 71);
pub const BORDER_SOFT: Color = rgb(40, 43, 51);
/// Input fields (Try it, search) — slightly darker than the card behind them.
pub const FIELD: Color = rgb(16, 17, 21);
/// Recessed tracks (segmented controls, scrollbars).
pub const TRACK: Color = rgb(17, 18, 22);

// Text.
pub const TEXT: Color = rgb(244, 245, 248);
pub const MUTED: Color = rgb(166, 171, 182);
pub const FAINT: Color = rgb(120, 126, 139);
pub const ON_ACCENT: Color = rgb(255, 255, 255);

// Accents, matching the tray icons.
pub const ACCENT: Color = rgb(38, 184, 104); // Phonetic (SERA)
pub const ACCENT_HOVER: Color = rgb(56, 202, 122);
pub const ACCENT_SOFT: Color = rgb(24, 50, 36);
pub const AMBER: Color = rgb(234, 150, 46); // Power Ge'ez
pub const AMBER_HOVER: Color = rgb(245, 166, 68);
pub const AMBER_SOFT: Color = rgb(56, 40, 22);
pub const GREY: Color = rgb(138, 144, 156);
pub const GREY_SOFT: Color = rgb(40, 43, 51);
pub const DANGER: Color = rgb(235, 95, 95);
pub const WARN: Color = rgb(242, 176, 74);
pub const WARN_SOFT: Color = rgb(56, 44, 24);

/// Replace the alpha channel of `color` (0.0 = transparent, 1.0 = opaque).
pub fn fade(color: Color, alpha: f32) -> Color {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    (color & 0x00FF_FFFF) | (a << 24)
}

/// Linearly mix two colours (RGB and alpha channels).
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        (ca + (cb - ca) * t).round().clamp(0.0, 255.0) as u32
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Display scaling for one DPI value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    pub dpi: u32,
}

impl Metrics {
    pub fn new(dpi: u32) -> Self {
        Self {
            dpi: if dpi == 0 { 96 } else { dpi },
        }
    }

    /// Scale a logical pixel value to physical pixels.
    pub fn px(&self, value: i32) -> i32 {
        (value * self.dpi as i32 + 48) / 96
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    /// Page title.
    H1,
    /// Card title.
    H2,
    Body,
    Small,
    Bold,
    /// Ethiopic sample text (Ebrima).
    Ethiopic,
    EthiopicSmall,
    /// Key sequences such as `selam`.
    Mono,
}

/// Which font family a text style wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Headings: Segoe UI Variable Display, falling back to Segoe UI.
    Display,
    /// Body copy: Segoe UI Variable Text, falling back to Segoe UI.
    Text,
    /// Ethiopic glyphs (Ebrima ships with Windows 10/11).
    Ethiopic,
    /// Key sequences: Cascadia Mono when installed, otherwise Consolas.
    Mono,
}

/// Font size (logical pixels), family and weight for one [`FontKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSpec {
    pub face: Face,
    pub px: i32,
    pub weight: u16,
}

pub const FONT_KINDS: [FontKind; 8] = [
    FontKind::H1,
    FontKind::H2,
    FontKind::Body,
    FontKind::Small,
    FontKind::Bold,
    FontKind::Ethiopic,
    FontKind::EthiopicSmall,
    FontKind::Mono,
];

pub fn font_spec(kind: FontKind) -> FontSpec {
    match kind {
        FontKind::H1 => FontSpec { face: Face::Display, px: 23, weight: 600 },
        FontKind::H2 => FontSpec { face: Face::Text, px: 15, weight: 600 },
        FontKind::Body => FontSpec { face: Face::Text, px: 14, weight: 400 },
        FontKind::Small => FontSpec { face: Face::Text, px: 12, weight: 400 },
        FontKind::Bold => FontSpec { face: Face::Text, px: 14, weight: 600 },
        FontKind::Ethiopic => FontSpec { face: Face::Ethiopic, px: 24, weight: 400 },
        FontKind::EthiopicSmall => FontSpec { face: Face::Ethiopic, px: 17, weight: 400 },
        FontKind::Mono => FontSpec { face: Face::Mono, px: 13, weight: 400 },
    }
}

impl FontKind {
    pub fn index(self) -> usize {
        match self {
            FontKind::H1 => 0,
            FontKind::H2 => 1,
            FontKind::Body => 2,
            FontKind::Small => 3,
            FontKind::Bold => 4,
            FontKind::Ethiopic => 5,
            FontKind::EthiopicSmall => 6,
            FontKind::Mono => 7,
        }
    }
}
