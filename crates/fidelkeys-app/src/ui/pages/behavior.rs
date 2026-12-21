//! Behavior page: pause-commit delay, mouse-click commit, tray notifications
//! and the "start with Windows" switch.

use crate::settings::{
    Settings, MAX_COMMIT_DELAY_MS, MIN_COMMIT_DELAY_MS,
};
use crate::ui::pages::{bullets, card, toggle};
use crate::ui::paint::{Align, Painter, Rect};
use crate::ui::theme::{self, Color, FontKind, Metrics};
use crate::ui::{Hit, Ui, View};

pub struct BehaviorLayout {
    pub content_h: i32,
    pub typing_card: Rect,
    pub typing_label: Rect,
    pub slider_title: Rect,
    pub slider: Rect,
    pub slider_value: Rect,
    pub slider_desc: Rect,
    pub divider_y: i32,
    pub click_row: Rect,
    pub notify_card: Rect,
    pub notify_row: Rect,
    pub startup_card: Rect,
    pub startup_row: Rect,
    pub startup_note: Rect,
    pub fixed_card: Rect,
    pub fixed_label: Rect,
    pub fixed_body: Rect,
}

pub fn layout(m: &Metrics, area: Rect, scroll: i32) -> BehaviorLayout {
    let px = |v: i32| m.px(v);
    let x = area.x;
    let w = area.w;
    let gap = px(14);
    let origin = area.y - scroll;
    let mut y = origin + px(2);
    let ix = x + px(20);
    let iw = w - px(40);

    // Typing card.
    let typing_card = Rect::new(x, y, w, px(214));
    let typing_label = Rect::new(ix, y + px(18), iw, px(16));
    let slider_title = Rect::new(ix, y + px(46), iw - px(110), px(18));
    let slider = Rect::new(ix, y + px(76), iw - px(120), px(26));
    let slider_value = Rect::new(x + w - px(20) - px(100), y + px(74), px(100), px(30));
    let slider_desc = Rect::new(ix, y + px(112), iw, px(36));
    let divider_y = y + px(154);
    let click_row = Rect::new(ix, y + px(162), iw, px(36));
    y += px(214) + gap;

    // Notifications card.
    let notify_card = Rect::new(x, y, w, px(68));
    let notify_row = Rect::new(ix, y + px(16), iw, px(36));
    y += px(68) + gap;

    // Startup card.
    let startup_card = Rect::new(x, y, w, px(120));
    let startup_row = Rect::new(ix, y + px(16), iw, px(36));
    let startup_note = Rect::new(ix, y + px(60), iw, px(38));
    y += px(120) + gap;

    // Fixed behaviour card.
    let fixed_card = Rect::new(x, y, w, px(250));
    let fixed_label = Rect::new(ix, y + px(18), iw, px(16));
    let fixed_body = Rect::new(ix, y + px(46), iw, px(194));
    y += px(250) + px(6);

    BehaviorLayout {
        content_h: y - origin,
        typing_card,
        typing_label,
        slider_title,
        slider,
        slider_value,
        slider_desc,
        divider_y,
        click_row,
        notify_card,
        notify_row,
        startup_card,
        startup_row,
        startup_note,
        fixed_card,
        fixed_label,
        fixed_body,
    }
}

pub fn hits(l: &BehaviorLayout, m: &Metrics) -> Vec<(Hit, Rect)> {
    let pad = m.px(10);
    vec![
        (
            Hit::DelaySlider,
            Rect::new(l.slider.x, l.slider.y - pad, l.slider.w, l.slider.h + pad * 2),
        ),
        (Hit::ToggleClick, l.click_row),
        (Hit::ToggleNotify, l.notify_row),
        (Hit::ToggleStartup, l.startup_row),
    ]
}

/// Value represented by a pointer at `x` on the delay slider.
pub fn delay_at(slider: Rect, x: i32) -> u32 {
    let t = ((x - slider.x) as f32 / slider.w.max(1) as f32).clamp(0.0, 1.0);
    let span = (MAX_COMMIT_DELAY_MS - MIN_COMMIT_DELAY_MS) as f32;
    let value = MIN_COMMIT_DELAY_MS as f32 + t * span;
    (((value / 10.0).round() as u32) * 10).clamp(MIN_COMMIT_DELAY_MS, MAX_COMMIT_DELAY_MS)
}

pub const FIXED: &[&str] = &[
    "Silent buffering: nothing provisional is shown and Backspace is never sent to your document.",
    "Space, Enter and Tab finish a pending syllable and then pass through.",
    "Esc cancels pending keys. Caps Lock is ignored in Amharic modes.",
    "Ctrl, Alt and Win combinations always pass through untouched.",
];

fn row_label(p: &mut Painter, row: Rect, text: &str, note: Option<&str>, note_color: Color) {
    let m = p.m;
    let w = row.w - m.px(64);
    if let Some(note) = note {
        p.text(
            Rect::new(row.x, row.y + m.px(2), w, m.px(20)),
            text,
            FontKind::Body,
            theme::TEXT,
            Align::Left,
        );
        p.text(
            Rect::new(row.x, row.y + m.px(22), w, m.px(16)),
            note,
            FontKind::Small,
            note_color,
            Align::Left,
        );
    } else {
        p.text(
            Rect::new(row.x, row.y, w, row.h),
            text,
            FontKind::Body,
            theme::TEXT,
            Align::Left,
        );
    }
}

pub fn paint(p: &mut Painter, l: &BehaviorLayout, ui: &Ui, view: &View) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    let settings: &Settings = view.settings;

    // --- Typing ----------------------------------------------------------
    card(p, &m, l.typing_card);
    p.text(l.typing_label, "TYPING", FontKind::Small, theme::MUTED, Align::Left);
    p.text(
        l.slider_title,
        "Pause before committing a pending syllable",
        FontKind::Body,
        theme::TEXT,
        Align::Left,
    );
    p.text(
        l.slider_value,
        &format!("{} ms", settings.commit_delay()),
        FontKind::Bold,
        theme::TEXT,
        Align::Right,
    );

    // Slider track, filled part and knob.
    let track_h = px(6);
    let track = Rect::new(l.slider.x, l.slider.center_y() - track_h / 2, l.slider.w, track_h);
    p.round(track, track_h / 2, theme::CONTROL);
    let t = ((settings.commit_delay() - MIN_COMMIT_DELAY_MS) as f32
        / (MAX_COMMIT_DELAY_MS - MIN_COMMIT_DELAY_MS) as f32)
        .clamp(0.0, 1.0);
    let knob = px(18);
    let knob_cx = l.slider.x + (t * l.slider.w as f32) as i32;
    let fill_w = (knob_cx - l.slider.x).max(track_h);
    p.round(Rect::new(track.x, track.y, fill_w, track_h), track_h / 2, theme::ACCENT);
    let slider_hover = ui.hover_amount(Hit::DelaySlider);
    let knob_t = if ui.dragging_delay { 1.0 } else { slider_hover };
    let knob_color = theme::mix(theme::ON_ACCENT, theme::TEXT, knob_t);
    p.round(
        Rect::new(knob_cx - knob / 2, l.slider.center_y() - knob / 2, knob, knob),
        knob / 2,
        theme::ACCENT,
    );
    p.round(
        Rect::new(
            knob_cx - knob / 2 + px(3),
            l.slider.center_y() - knob / 2 + px(3),
            knob - px(6),
            knob - px(6),
        ),
        (knob - px(6)) / 2,
        knob_color,
    );

    p.paragraph(
        l.slider_desc,
        "A longer pause keeps syllables together; a shorter one makes a lone consonant appear sooner. Default: 500 ms.",
        FontKind::Small,
        theme::MUTED,
    );
    p.hairline(l.slider.x, l.divider_y, l.click_row.w, theme::BORDER_SOFT);
    row_label(
        p,
        Rect::new(l.click_row.x, l.click_row.y, l.click_row.w, l.click_row.h),
        "Commit buffered text on mouse click",
        None,
        theme::MUTED,
    );
    toggle(
        p,
        &m,
        l.click_row,
        ui.toggle_pos(0),
        ui.hover_amount(Hit::ToggleClick),
    );

    // --- Notifications ---------------------------------------------------
    card(p, &m, l.notify_card);
    row_label(
        p,
        l.notify_row,
        "Show a tray notification when the layout changes",
        None,
        theme::MUTED,
    );
    toggle(
        p,
        &m,
        l.notify_row,
        ui.toggle_pos(1),
        ui.hover_amount(Hit::ToggleNotify),
    );

    // --- Startup ---------------------------------------------------------
    card(p, &m, l.startup_card);
    row_label(
        p,
        l.startup_row,
        "Start FidelKeys when I sign in",
        None,
        theme::MUTED,
    );
    toggle(
        p,
        &m,
        l.startup_row,
        ui.toggle_pos(2),
        ui.hover_amount(Hit::ToggleStartup),
    );
    let (note, color) = match &ui.startup_error {
        Some(error) => (format!("Could not update the startup entry: {error}"), theme::WARN),
        None => (
            "Adds one entry under HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run. No administrator rights needed."
                .to_string(),
            theme::FAINT,
        ),
    };
    p.paragraph(l.startup_note, &note, FontKind::Small, color);

    // --- Fixed behaviour -------------------------------------------------
    card(p, &m, l.fixed_card);
    p.text(l.fixed_label, "ALWAYS ON", FontKind::Small, theme::MUTED, Align::Left);
    bullets(p, &m, l.fixed_body, FIXED, theme::MUTED);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_at_maps_and_snaps_to_ten_millisecond_steps() {
        let slider = Rect::new(10, 0, 100, 20);
        assert_eq!(delay_at(slider, 10), 200);
        assert_eq!(delay_at(slider, 0), 200);
        assert_eq!(delay_at(slider, 60), 600);
        assert_eq!(delay_at(slider, 110), 1000);
        assert_eq!(delay_at(slider, 9999), 1000);
        // Snapped to 10 ms.
        assert_eq!(delay_at(slider, 13), 220);
    }
}
