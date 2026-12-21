//! Shared drawing helpers and page modules for the control panel.
//!
//! Helpers that react to the pointer or to a selection take the eased values
//! from [`crate::ui::Ui`] (hover amount, pill position, toggle amount) so
//! every transition is a short colour or position tween rather than a snap.

pub mod about;
pub mod behavior;
pub mod chrome;
pub mod general;
pub mod hotkey;
pub mod layouts;

use crate::session::Mode;
use crate::ui::paint::{Align, Painter, Rect, RectF};
use crate::ui::theme::{self, Color, FontKind, Metrics};

pub const SIDEBAR_W: i32 = 216;
pub const PAD: i32 = 26;
pub const HEADER_H: i32 = 104;
pub const GAP: i32 = 14;
pub const CARD_PAD: i32 = 20;
pub const SCROLLBAR_W: i32 = 6;

pub fn mode_color(mode: Mode) -> Color {
    match mode {
        Mode::English => theme::GREY,
        Mode::Sera => theme::ACCENT,
        Mode::Power => theme::AMBER,
    }
}

pub fn mode_soft(mode: Mode) -> Color {
    match mode {
        Mode::English => theme::GREY_SOFT,
        Mode::Sera => theme::ACCENT_SOFT,
        Mode::Power => theme::AMBER_SOFT,
    }
}

/// Mode accent colour at a fractional mode position (0 English, 1 SERA,
/// 2 Power), used to tween accents while the active mode changes.
pub fn mode_color_at(pos: f32) -> Color {
    let pos = pos.clamp(0.0, 2.0);
    let i = pos.floor() as usize;
    let j = (i + 1).min(2);
    let colors = [theme::GREY, theme::ACCENT, theme::AMBER];
    theme::mix(colors[i], colors[j], pos - i as f32)
}

pub fn mode_soft_at(pos: f32) -> Color {
    let pos = pos.clamp(0.0, 2.0);
    let i = pos.floor() as usize;
    let j = (i + 1).min(2);
    let colors = [theme::GREY_SOFT, theme::ACCENT_SOFT, theme::AMBER_SOFT];
    theme::mix(colors[i], colors[j], pos - i as f32)
}

pub fn layout_color(layout: crate::session::Layout) -> Color {
    match layout {
        crate::session::Layout::Sera => theme::ACCENT,
        crate::session::Layout::Power => theme::AMBER,
    }
}

pub fn layout_soft(layout: crate::session::Layout) -> Color {
    match layout {
        crate::session::Layout::Sera => theme::ACCENT_SOFT,
        crate::session::Layout::Power => theme::AMBER_SOFT,
    }
}

/// A standard card: rounded, raised from the background, 1px soft border.
pub fn card(p: &mut Painter, m: &Metrics, r: Rect) {
    p.outlined(r, m.px(14), theme::CARD, theme::BORDER_SOFT);
}

/// Small uppercase section label.
pub fn label(p: &mut Painter, r: Rect, text: &str) {
    p.text(r, text, FontKind::Small, theme::MUTED, Align::Left);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Ghost,
}

/// `hover` is the eased hover/press amount (0..1).
pub fn button(
    p: &mut Painter,
    m: &Metrics,
    r: Rect,
    text: &str,
    style: ButtonStyle,
    hover: f32,
) {
    let h = hover.clamp(0.0, 1.0);
    let (fill, border, text_color) = match style {
        ButtonStyle::Primary => (
            theme::mix(theme::ACCENT, theme::ACCENT_HOVER, h),
            theme::mix(theme::ACCENT, theme::ACCENT_HOVER, h),
            theme::ON_ACCENT,
        ),
        ButtonStyle::Secondary => (
            theme::mix(theme::CONTROL, theme::CONTROL_HOVER, h),
            theme::mix(theme::BORDER, theme::CONTROL_ACTIVE, h),
            theme::TEXT,
        ),
        ButtonStyle::Ghost => (
            theme::mix(theme::CARD, theme::CONTROL, h),
            theme::mix(theme::CARD, theme::CONTROL, h),
            theme::mix(theme::MUTED, theme::TEXT, h),
        ),
    };
    p.outlined(r, m.px(9), fill, border);
    p.text(r, text, FontKind::Bold, text_color, Align::Center);
}

/// A pill-shaped badge with centred text.
pub fn badge(p: &mut Painter, _m: &Metrics, r: Rect, text: &str, fill: Color, text_color: Color) {
    p.round(r, r.h / 2, fill);
    p.text(r, text, FontKind::Small, text_color, Align::Center);
}

/// Draw a row of keycaps starting at `x`, vertically centred in a band of
/// height `h` at `y`. Returns the x just after the last cap.
pub fn keycaps(
    p: &mut Painter,
    m: &Metrics,
    x: i32,
    y: i32,
    h: i32,
    labels: &[String],
    big: bool,
) -> i32 {
    let font = if big { FontKind::H2 } else { FontKind::Bold };
    let pad = m.px(if big { 14 } else { 10 });
    let gap = m.px(6);
    let mut cx = x;
    for text in labels {
        let w = (p.text_width(text, font) + pad * 2).max(h);
        let r = Rect::new(cx, y, w, h);
        p.outlined(r, m.px(8), theme::CONTROL, theme::BORDER);
        p.text(r, text, font, theme::TEXT, Align::Center);
        cx += w + gap;
    }
    cx
}

/// Width a row of keycaps would take, without drawing.
pub fn keycaps_width(p: &mut Painter, m: &Metrics, h: i32, labels: &[String], big: bool) -> i32 {
    let font = if big { FontKind::H2 } else { FontKind::Bold };
    let pad = m.px(if big { 14 } else { 10 });
    let gap = m.px(6);
    let mut total = 0;
    for text in labels {
        total += (p.text_width(text, font) + pad * 2).max(h) + gap;
    }
    total
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> RectF {
    RectF::new(
        lerp(a.x as f32, b.x as f32, t),
        lerp(a.y as f32, b.y as f32, t),
        lerp(a.w as f32, b.w as f32, t),
        lerp(a.h as f32, b.h as f32, t),
    )
}

/// A segmented control: a recessed track with one sliding pill.
///
/// `selected` decides which label is emphasised; `position` (0..len-1, eased)
/// places the pill, so switching tabs slides it across instead of jumping.
/// `hover(i)` is the eased hover amount of pill `i`.
#[allow(clippy::too_many_arguments)]
pub fn segmented(
    p: &mut Painter,
    m: &Metrics,
    container: Rect,
    pills: &[Rect],
    labels: &[&str],
    selected: Option<usize>,
    position: f32,
    hover: impl Fn(usize) -> f32,
    colors: &[Color],
) {
    let n = pills.len();
    if n == 0 {
        return;
    }
    p.outlined(container, m.px(12), theme::TRACK, theme::BORDER_SOFT);

    let last = (n - 1) as f32;
    let pos = position.clamp(0.0, last);
    let i0 = pos.floor() as usize;
    let i1 = (i0 + 1).min(n - 1);
    let frac = (pos - i0 as f32).clamp(0.0, 1.0);
    let pill = lerp_rect(pills[i0], pills[i1], frac);
    let c0 = colors.get(i0).copied().unwrap_or(theme::ACCENT);
    let c1 = colors.get(i1).copied().unwrap_or(c0);
    let pill_color = theme::mix(c0, c1, frac);
    p.round_f(pill, m.px(9) as f32, pill_color);

    for (i, r) in pills.iter().enumerate() {
        let h = hover(i).clamp(0.0, 1.0);
        if h > 0.004 {
            p.round_f(
                RectF::from_rect(*r),
                m.px(9) as f32,
                theme::fade(theme::CONTROL, 0.85 * h),
            );
        }
        // Label brightness follows the sliding pill so the two colours never
        // cross over into low contrast mid-transition.
        let near = (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0);
        let base = theme::mix(theme::MUTED, theme::TEXT, 0.85 * h);
        let color = theme::mix(base, theme::ON_ACCENT, near);
        let font = if selected == Some(i) {
            FontKind::Bold
        } else {
            FontKind::Body
        };
        p.text(
            *r,
            labels.get(i).copied().unwrap_or(""),
            font,
            color,
            Align::Center,
        );
    }
}

/// Round toggle switch drawn at the right edge of `row`.
///
/// `amount` is the eased switch position (0 = off, 1 = on); `hover` is the
/// eased hover amount.
pub fn toggle(p: &mut Painter, m: &Metrics, row: Rect, amount: f32, hover: f32) {
    let w = m.px(46);
    let h = m.px(26);
    let track = Rect::new(row.right() - w, row.y + (row.h - h) / 2, w, h);
    let a = amount.clamp(0.0, 1.0);
    let hv = hover.clamp(0.0, 1.0);

    let off = theme::mix(theme::CONTROL, theme::CONTROL_HOVER, hv);
    let on = theme::mix(theme::ACCENT, theme::ACCENT_HOVER, hv);
    let fill = theme::mix(off, on, a);
    p.round(track, h / 2, fill);

    // A subtle outline keeps the off state legible; it fades as the switch
    // turns on so the coloured fill reads as a solid pill.
    let outline = theme::mix(theme::BORDER, theme::mix(theme::ACCENT, theme::ACCENT_HOVER, hv), a);
    let width = (m.px(1) as f32).max(1.0);
    let half = width / 2.0;
    let inside = RectF::new(
        track.x as f32 + half,
        track.y as f32 + half,
        track.w as f32 - width,
        track.h as f32 - width,
    );
    p.stroke_round_f(inside, (h as f32 - width) / 2.0, outline, width);

    let knob = m.px(20);
    let inset = m.px(3);
    let left = track.x + inset;
    let right = track.right() - knob - inset;
    let kx = lerp(left as f32, right as f32, a);
    let ky = (track.y + (track.h - knob) / 2) as f32;
    let knob_color = theme::mix(theme::MUTED, theme::ON_ACCENT, a);
    p.round_f(
        RectF::new(kx, ky, knob as f32, knob as f32),
        knob as f32 / 2.0,
        knob_color,
    );
}

/// A bullet list inside `r`. Returns the height used.
pub fn bullets(p: &mut Painter, m: &Metrics, r: Rect, items: &[&str], color: Color) -> i32 {
    let dot = m.px(5);
    let indent = m.px(18);
    let line_h = p.line_height(FontKind::Small) + m.px(3);
    let mut y = r.y;
    for item in items {
        p.round(Rect::new(r.x, y + line_h / 2 - dot / 2, dot, dot), dot / 2, theme::ACCENT);
        let text_rect = Rect::new(r.x + indent, y, r.w - indent, m.px(200));
        let h = p.paragraph(text_rect, item, FontKind::Small, color);
        y += h.max(line_h) + m.px(7);
    }
    y - r.y
}

/// Total height the same bullet list would take.
pub fn bullets_height(p: &mut Painter, m: &Metrics, w: i32, items: &[&str]) -> i32 {
    let indent = m.px(18);
    let line_h = p.line_height(FontKind::Small) + m.px(3);
    let mut total = 0;
    for item in items {
        let h = p.paragraph_height(w - indent, item, FontKind::Small);
        total += h.max(line_h) + m.px(7);
    }
    total
}

/// Draw a focus ring around `r` when the keyboard focus is on it.
pub fn focus_ring(p: &mut Painter, m: &Metrics, r: Rect, focused: bool) {
    if !focused {
        return;
    }
    let ring = r.inset(-m.px(3));
    p.outlined(ring, m.px(12), theme::CARD, theme::ACCENT);
}
