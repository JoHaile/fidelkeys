//! The frame around every page: sidebar, header and scrollbar.

use crate::session::Session;
use crate::ui::pages::{mode_color_at, PAD, SIDEBAR_W};
use crate::ui::paint::{Align, Painter, Rect, RectF};
use crate::ui::theme::{self, FontKind, Metrics};
use crate::ui::{Hit, Ui, PAGES};

pub struct SidebarLayout {
    pub area: Rect,
    pub mark: Rect,
    pub brand: Rect,
    pub brand_sub: Rect,
    pub nav: [Rect; 5],
    pub status: Rect,
    pub status_dot: Rect,
    pub status_title: Rect,
    pub status_sub: Rect,
}

pub fn sidebar(m: &Metrics, _w: i32, h: i32) -> SidebarLayout {
    let sw = m.px(SIDEBAR_W);
    let nav_x = m.px(12);
    let nav_w = sw - m.px(24);
    let mut nav = [Rect::default(); 5];
    let mut y = m.px(108);
    for slot in nav.iter_mut() {
        *slot = Rect::new(nav_x, y, nav_w, m.px(40));
        y += m.px(46);
    }
    let status_h = m.px(58);
    let status = Rect::new(m.px(12), h - status_h - m.px(14), sw - m.px(24), status_h);
    SidebarLayout {
        area: Rect::new(0, 0, sw, h),
        mark: Rect::new(m.px(22), m.px(31), m.px(16), m.px(16)),
        brand: Rect::new(m.px(46), m.px(24), sw - m.px(54), m.px(28)),
        brand_sub: Rect::new(m.px(22), m.px(58), sw - m.px(30), m.px(18)),
        nav,
        status,
        status_dot: Rect::new(status.x + m.px(14), status.y + m.px(17), m.px(9), m.px(9)),
        status_title: Rect::new(
            status.x + m.px(32),
            status.y + m.px(9),
            status.w - m.px(40),
            m.px(20),
        ),
        status_sub: Rect::new(
            status.x + m.px(32),
            status.y + m.px(29),
            status.w - m.px(40),
            m.px(18),
        ),
    }
}

pub fn paint_sidebar(p: &mut Painter, l: &SidebarLayout, ui: &Ui, session: &Session) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    p.fill(l.area, theme::SIDEBAR);
    p.fill(
        Rect::new(l.area.right() - m.px(1).max(1), 0, m.px(1).max(1), l.area.h),
        theme::BORDER_SOFT,
    );

    // Brand.
    p.round(l.mark, px(5), theme::ACCENT);
    p.round(
        Rect::new(l.mark.x + px(4), l.mark.y + px(4), l.mark.w - px(8), l.mark.h - px(8)),
        px(2),
        theme::ACCENT_HOVER,
    );
    p.text(l.brand, "FidelKeys", FontKind::H2, theme::TEXT, Align::Left);
    p.text(
        l.brand_sub,
        "Amharic keyboard",
        FontKind::Small,
        theme::FAINT,
        Align::Left,
    );

    // Hover wash behind a nav item.
    for (i, page) in PAGES.iter().enumerate() {
        let r = l.nav[i];
        let amount = ui.hover_amount(Hit::Nav(*page));
        if amount > 0.004 {
            p.round_f(
                RectF::from_rect(r),
                px(10) as f32,
                theme::fade(theme::CONTROL, 0.55 * amount),
            );
        }
    }

    // Sliding selection pill and accent bar. The pill glides between rows
    // as the page changes.
    let n = PAGES.len();
    let pos = ui.sidebar_pos().clamp(0.0, (n - 1) as f32);
    let i0 = pos.floor() as usize;
    let i1 = (i0 + 1).min(n - 1);
    let frac = pos - i0 as f32;
    let a = l.nav[i0];
    let b = l.nav[i1];
    let pill_y = a.y as f32 + (b.y as f32 - a.y as f32) * frac;
    let pill = RectF::new(a.x as f32, pill_y, a.w as f32, a.h as f32);
    p.round_f(pill, px(10) as f32, theme::CARD_RAISED);
    let border_w = (px(1) as f32).max(1.0);
    p.stroke_round_f(
        RectF::new(
            pill.x + border_w / 2.0,
            pill.y + border_w / 2.0,
            pill.w - border_w,
            pill.h - border_w,
        ),
        (px(10) as f32 - border_w / 2.0).max(0.0),
        theme::BORDER,
        border_w,
    );
    p.round_f(
        RectF::new(
            pill.x,
            pill.y + px(9) as f32,
            px(3) as f32,
            (pill.h - px(18) as f32).max(1.0),
        ),
        (px(3) as f32) / 2.0,
        theme::ACCENT,
    );

    // Labels: brightness follows how close the sliding pill is.
    for (i, page) in PAGES.iter().enumerate() {
        let r = l.nav[i];
        let near = (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0);
        let color = theme::mix(theme::MUTED, theme::TEXT, near);
        let font = if near > 0.5 {
            FontKind::Bold
        } else {
            FontKind::Body
        };
        p.text(
            Rect::new(r.x + px(18), r.y, r.w - px(18), r.h),
            page.title(),
            font,
            color,
            Align::Left,
        );
    }

    // Bottom status card.
    p.outlined(l.status, px(12), theme::CARD, theme::BORDER_SOFT);
    p.round(
        l.status_dot,
        l.status_dot.w / 2,
        mode_color_at(ui.mode_pos()),
    );
    p.text(
        l.status_title,
        session.mode().display_name(),
        FontKind::Bold,
        theme::TEXT,
        Align::Left,
    );
    p.text(
        l.status_sub,
        &session.hotkey().label(),
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );

    // Quiet in-app note about the title-bar buttons, instead of a tray
    // balloon every time the panel opens or hides.
    let hint = "− hides to tray  ·  ✕ quits FidelKeys. Reopen: right-click the tray icon → Settings….";
    let hint_w = l.status.w - px(4);
    let hint_h = p.paragraph_height(hint_w, hint, FontKind::Small);
    let hint_rect = Rect::new(
        l.status.x + px(2),
        l.status.y - hint_h - px(10),
        hint_w,
        hint_h,
    );
    p.paragraph(hint_rect, hint, FontKind::Small, theme::FAINT);
}

/// Where the page title and subtitle go.
pub fn header(m: &Metrics, w: i32) -> (Rect, Rect) {
    let x = m.px(SIDEBAR_W) + m.px(PAD);
    let width = (w - x - m.px(PAD)).max(m.px(100));
    (
        Rect::new(x, m.px(22), width, m.px(32)),
        Rect::new(x, m.px(58), width, m.px(18)),
    )
}

/// The scrolling content viewport for a page.
pub fn content_area(m: &Metrics, w: i32, h: i32) -> Rect {
    let x = m.px(SIDEBAR_W) + m.px(PAD);
    let y = m.px(super::HEADER_H);
    let cw = (w - x - m.px(PAD) - m.px(super::SCROLLBAR_W) - m.px(4)).max(m.px(240));
    let ch = (h - y - m.px(12)).max(m.px(120));
    Rect::new(x, y, cw, ch)
}

pub fn paint_scrollbar(p: &mut Painter, m: &Metrics, viewport: Rect, content_h: i32, scroll: i32) {
    if content_h <= viewport.h || viewport.h <= 0 {
        return;
    }
    let sw = m.px(super::SCROLLBAR_W);
    let x = viewport.right() + m.px(8);
    let track = Rect::new(x, viewport.y, sw, viewport.h);
    let thumb_h = ((viewport.h as i64 * viewport.h as i64) / content_h as i64)
        .clamp(m.px(28) as i64, viewport.h as i64) as i32;
    let max_scroll = (content_h - viewport.h).max(1);
    let thumb_y = viewport.y
        + ((viewport.h - thumb_h) as i64 * scroll as i64 / max_scroll as i64) as i32;
    p.round(track, sw / 2, theme::TRACK);
    p.round(Rect::new(x, thumb_y, sw, thumb_h), sw / 2, theme::BORDER);
}
