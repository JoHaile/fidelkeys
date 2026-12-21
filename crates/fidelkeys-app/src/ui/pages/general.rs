//! General page: active mode, the Try-it box, default layout and hotkey.

use crate::session::{Layout, Mode};
use crate::ui::pages::{
    button, card, keycaps, label, layout_color, mode_color_at, mode_soft_at, segmented,
    ButtonStyle,
};
use crate::ui::paint::{Align, Painter, Rect};
use crate::ui::theme::{self, FontKind, Metrics};
use crate::ui::{Hit, Ui, View};

pub struct GeneralLayout {
    pub content_h: i32,
    pub mode_card: Rect,
    pub mode_label: Rect,
    pub mode_badge: Rect,
    pub mode_seg: Rect,
    pub mode_pills: [Rect; 3],
    pub mode_hint: Rect,
    pub try_card: Rect,
    pub try_title: Rect,
    pub try_sub: Rect,
    pub try_clear: Rect,
    pub try_field: Rect,
    pub try_divider_y: i32,
    pub sera_label: Rect,
    pub sera_out: Rect,
    pub power_label: Rect,
    pub power_out: Rect,
    pub try_note: Rect,
    pub layout_card: Rect,
    pub layout_label: Rect,
    pub layout_seg: Rect,
    pub layout_pills: [Rect; 2],
    pub layout_hint: Rect,
    pub hotkey_card: Rect,
    pub hotkey_label: Rect,
    pub hotkey_caps: Rect,
    pub hotkey_edit: Rect,
}

pub const MODES: [Mode; 3] = [Mode::English, Mode::Sera, Mode::Power];
pub const LAYOUTS: [Layout; 2] = [Layout::Sera, Layout::Power];

fn mode_index(mode: Mode) -> usize {
    MODES.iter().position(|m| *m == mode).unwrap_or(1)
}

fn layout_index(layout: Layout) -> usize {
    LAYOUTS.iter().position(|l| *l == layout).unwrap_or(0)
}

pub fn layout(m: &Metrics, area: Rect, scroll: i32) -> GeneralLayout {
    let px = |v: i32| m.px(v);
    let x = area.x;
    let w = area.w;
    let gap = px(14);
    let origin = area.y - scroll;
    let mut y = origin + px(2);
    let ix = x + px(20);
    let iw = w - px(40);

    // Active mode card.
    let mode_card = Rect::new(x, y, w, px(160));
    let mode_label = Rect::new(ix, y + px(18), iw - px(140), px(16));
    let mode_badge = Rect::new(x + w - px(20) - px(132), y + px(16), px(132), px(26));
    let mode_seg = Rect::new(ix, y + px(48), px(390).min(iw), px(46));
    let inner = mode_seg.inset(px(4));
    let pw = (inner.w - px(12)) / 3;
    let mode_pills = [0, 1, 2].map(|i| Rect::new(inner.x + i * (pw + px(6)), inner.y, pw, inner.h));
    let mode_hint = Rect::new(ix, y + px(104), iw, px(40));
    y += px(160) + gap;

    // Try it card.
    let try_card = Rect::new(x, y, w, px(244));
    let try_title = Rect::new(ix, y + px(16), px(300), px(22));
    let try_sub = Rect::new(ix, y + px(40), iw - px(90), px(18));
    let try_clear = Rect::new(x + w - px(20) - px(72), y + px(14), px(72), px(30));
    let try_field = Rect::new(ix, y + px(68), iw, px(44));
    let try_divider_y = y + px(126);
    let sera_label = Rect::new(ix, y + px(140), px(76), px(30));
    let sera_out = Rect::new(ix + px(80), y + px(136), iw - px(80), px(38));
    let power_label = Rect::new(ix, y + px(184), px(76), px(30));
    let power_out = Rect::new(ix + px(80), y + px(180), iw - px(80), px(38));
    let try_note = Rect::new(ix, y + px(222), iw, px(16));
    y += px(244) + gap;

    // Default Amharic layout card.
    let layout_card = Rect::new(x, y, w, px(126));
    let layout_label = Rect::new(ix, y + px(18), iw, px(16));
    let layout_seg = Rect::new(ix, y + px(44), px(368).min(iw), px(42));
    let inner = layout_seg.inset(px(4));
    let pw = (inner.w - px(6)) / 2;
    let layout_pills = [0, 1].map(|i| Rect::new(inner.x + i * (pw + px(6)), inner.y, pw, inner.h));
    let layout_hint = Rect::new(ix, y + px(96), iw, px(18));
    y += px(126) + gap;

    // Hotkey card.
    let hotkey_card = Rect::new(x, y, w, px(96));
    let hotkey_label = Rect::new(ix, y + px(18), iw, px(16));
    let hotkey_edit = Rect::new(x + w - px(20) - px(84), y + px(44), px(84), px(34));
    let hotkey_caps = Rect::new(ix, y + px(44), iw - px(100), px(34));
    y += px(96) + px(6);

    GeneralLayout {
        content_h: y - origin,
        mode_card,
        mode_label,
        mode_badge,
        mode_seg,
        mode_pills,
        mode_hint,
        try_card,
        try_title,
        try_sub,
        try_clear,
        try_field,
        try_divider_y,
        sera_label,
        sera_out,
        power_label,
        power_out,
        try_note,
        layout_card,
        layout_label,
        layout_seg,
        layout_pills,
        layout_hint,
        hotkey_card,
        hotkey_label,
        hotkey_caps,
        hotkey_edit,
    }
}

pub fn hits(l: &GeneralLayout) -> Vec<(Hit, Rect)> {
    let mut out = vec![(Hit::TryIt, l.try_field)];
    for (i, r) in l.mode_pills.iter().enumerate() {
        out.push((Hit::Mode(MODES[i]), *r));
    }
    out.push((Hit::ClearPreview, l.try_clear));
    for (i, r) in l.layout_pills.iter().enumerate() {
        out.push((Hit::Layout(LAYOUTS[i]), *r));
    }
    out.push((Hit::HotkeyEdit, l.hotkey_edit));
    out
}


fn draw_output(p: &mut Painter, r: Rect, done: &str, pending: &str) {
    if done.is_empty() && pending.is_empty() {
        p.text(r, "—", FontKind::Ethiopic, theme::FAINT, Align::Left);
        return;
    }
    let mut x = r.x;
    if !done.is_empty() {
        let w = p.text_width(done, FontKind::Ethiopic);
        let mr = Rect::new(x, r.y, w.max(1) + 4, r.h);
        p.text(mr, done, FontKind::Ethiopic, theme::TEXT, Align::Left);
        x += w;
    }
    if !pending.is_empty() {
        let pr = Rect::new(x, r.y + 2, (r.right() - x).max(8), r.h - 4);
        p.text(pr, pending, FontKind::Body, theme::FAINT, Align::Left);
    }
}

pub fn paint(p: &mut Painter, l: &GeneralLayout, ui: &Ui, view: &View) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    let mode = view.session.mode();
    let hotkey = view.session.hotkey();

    // --- Active mode -----------------------------------------------------
    card(p, &m, l.mode_card);
    label(p, l.mode_label, "ACTIVE MODE");
    let badge_text = if mode == Mode::English {
        "ENGLISH"
    } else {
        "TYPING AMHARIC"
    };
    let mode_pos = ui.mode_pos();
    p.round(l.mode_badge, l.mode_badge.h / 2, mode_soft_at(mode_pos));
    p.round(
        Rect::new(
            l.mode_badge.x + px(12),
            l.mode_badge.center_y() - px(4),
            px(8),
            px(8),
        ),
        px(4),
        mode_color_at(mode_pos),
    );
    p.text(
        Rect::new(
            l.mode_badge.x + px(26),
            l.mode_badge.y,
            l.mode_badge.w - px(32),
            l.mode_badge.h,
        ),
        badge_text,
        FontKind::Small,
        theme::TEXT,
        Align::Center,
    );

    segmented(
        p,
        &m,
        l.mode_seg,
        &l.mode_pills,
        &["English", "Phonetic (SERA)", "Power Ge'ez"],
        Some(mode_index(mode)),
        mode_pos,
        |i| ui.hover_amount(Hit::Mode(MODES[i])),
        &[theme::GREY, theme::ACCENT, theme::AMBER],
    );
    let hint = format!(
        "Press {} to switch between English and {}.",
        hotkey.label(),
        view.session.last_amharic().display_name()
    );
    p.paragraph(l.mode_hint, &hint, FontKind::Small, theme::MUTED);

    // --- Try it ----------------------------------------------------------
    card(p, &m, l.try_card);
    p.text(l.try_title, "Try it", FontKind::H2, theme::TEXT, Align::Left);
    p.text(
        l.try_sub,
        "Type here to compare both layouts. Nothing is sent to other apps.",
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );
    button(
        p,
        &m,
        l.try_clear,
        "Clear",
        ButtonStyle::Secondary,
        ui.hover_amount(Hit::ClearPreview),
    );

    let focused = ui.preview_focus;
    let try_hover = ui.hover_amount(Hit::TryIt);
    if focused {
        p.outlined(l.try_field, px(11), theme::FIELD, theme::ACCENT);
    } else {
        let border = theme::mix(theme::BORDER, theme::MUTED, try_hover);
        let fill = theme::mix(theme::FIELD, theme::CONTROL, 0.25 * try_hover);
        p.outlined(l.try_field, px(11), fill, border);
    }
    let text_rect = Rect::new(
        l.try_field.x + px(14),
        l.try_field.y,
        l.try_field.w - px(28),
        l.try_field.h,
    );
    if ui.preview.raw.is_empty() {
        p.text(
            text_rect,
            "Click here, then type: selam",
            FontKind::Body,
            theme::FAINT,
            Align::Left,
        );
    } else {
        p.text(text_rect, &ui.preview.raw, FontKind::Mono, theme::TEXT, Align::Left);
    }
    if focused && ui.caret_on {
        let width = if ui.preview.raw.is_empty() {
            0
        } else {
            p.text_width(&ui.preview.raw, FontKind::Mono)
        };
        let caret_x = (l.try_field.x + px(14) + width + px(2))
            .clamp(l.try_field.x + px(10), l.try_field.right() - px(14));
        p.fill(
            Rect::new(caret_x, l.try_field.y + px(11), px(2), l.try_field.h - px(22)),
            theme::ACCENT,
        );
    }

    p.hairline(
        l.try_field.x,
        l.try_divider_y,
        l.try_field.w,
        theme::BORDER_SOFT,
    );

    // SERA row.
    p.round(
        Rect::new(l.sera_label.x, l.sera_label.center_y() - px(4), px(8), px(8)),
        px(4),
        layout_color(Layout::Sera),
    );
    p.text(
        Rect::new(l.sera_label.x + px(15), l.sera_label.y, l.sera_label.w, l.sera_label.h),
        "SERA",
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );
    draw_output(
        p,
        l.sera_out,
        &ui.preview.sera_out,
        ui.preview.sera_pending(),
    );

    // Power Ge'ez row.
    p.round(
        Rect::new(l.power_label.x, l.power_label.center_y() - px(4), px(8), px(8)),
        px(4),
        layout_color(Layout::Power),
    );
    p.text(
        Rect::new(l.power_label.x + px(15), l.power_label.y, l.power_label.w, l.power_label.h),
        "POWER",
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );
    draw_output(
        p,
        l.power_out,
        &ui.preview.power_out,
        ui.preview.power_pending(),
    );
    p.text(
        l.try_note,
        "Both rows follow every key. Backspace edits pending keys; Esc cancels pending keys.",
        FontKind::Small,
        theme::FAINT,
        Align::Left,
    );

    // --- Default Amharic layout -----------------------------------------
    card(p, &m, l.layout_card);
    label(p, l.layout_label, "DEFAULT AMHARIC LAYOUT");
    segmented(
        p,
        &m,
        l.layout_seg,
        &l.layout_pills,
        &["Phonetic (SERA)", "Power Ge'ez"],
        Some(layout_index(view.session.last_amharic())),
        ui.layout_pos(),
        |i| ui.hover_amount(Hit::Layout(LAYOUTS[i])),
        &[theme::ACCENT, theme::AMBER],
    );
    p.text(
        l.layout_hint,
        "The toggle hotkey always returns to this layout.",
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );

    // --- Hotkey ----------------------------------------------------------
    card(p, &m, l.hotkey_card);
    label(p, l.hotkey_label, "TOGGLE HOTKEY");
    let mut caps: Vec<String> = hotkey.modifier_labels().into_iter().map(str::to_string).collect();
    caps.push(hotkey.key_label());
    keycaps(p, &m, l.hotkey_caps.x, l.hotkey_caps.y, l.hotkey_caps.h, &caps, false);
    button(
        p,
        &m,
        l.hotkey_edit,
        "Change",
        ButtonStyle::Secondary,
        ui.hover_amount(Hit::HotkeyEdit),
    );
}
