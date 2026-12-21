//! Layouts page: the two layouts, which one the hotkey returns to, and a
//! key-map browser generated from the loaded profiles.
//!
//! Every rule in a profile is shown: chips wrap onto as many lines as a key
//! family needs, so no mapping is ever hidden behind a "+N" badge.

use crate::session::{Layout, Session};
use crate::ui::keymap::{self, Group};
use crate::ui::pages::{button, card, keycaps, segmented, ButtonStyle};
use crate::ui::paint::{Align, Painter, Rect};
use crate::ui::theme::{self, FontKind, Metrics};
use crate::ui::{Hit, Ui};

/// Chip sizes and wrapping for the key-map grid, all in physical pixels.
#[derive(Debug, Clone, Copy)]
pub struct KeymapGrid {
    pub key_w: i32,
    pub key_h: i32,
    pub key_gap: i32,
    pub chip_w: i32,
    pub chip_h: i32,
    pub gap: i32,
    pub pad_y: i32,
    pub row_min_h: i32,
    pub per_row: usize,
}

impl KeymapGrid {
    pub fn new(m: &Metrics, row_w: i32) -> Self {
        let key_w = m.px(38);
        let key_gap = m.px(8);
        let chip_w = m.px(64);
        let gap = m.px(4);
        let avail = (row_w - key_w - key_gap).max(chip_w);
        let per_row = (((avail + gap) / (chip_w + gap)).max(1)) as usize;
        Self {
            key_w,
            key_h: m.px(26),
            key_gap,
            chip_w,
            chip_h: m.px(34),
            gap,
            pad_y: m.px(8),
            row_min_h: m.px(44),
            per_row,
        }
    }

    pub fn row_height(&self, forms: usize) -> i32 {
        let per_row = self.per_row.max(1);
        let lines = ((forms + per_row - 1) / per_row).max(1) as i32;
        (lines * self.chip_h + (lines - 1) * self.gap + 2 * self.pad_y).max(self.row_min_h)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RowGeom {
    pub y: i32,
    pub h: i32,
}

pub struct LayoutsLayout {
    pub content_h: i32,
    pub sera_card: Rect,
    pub sera_title: Rect,
    pub sera_badge: Option<Rect>,
    pub sera_sample_y: i32,
    pub sera_desc: Rect,
    pub sera_btn: Option<Rect>,
    pub power_card: Rect,
    pub power_title: Rect,
    pub power_badge: Option<Rect>,
    pub power_sample_y: i32,
    pub power_desc: Rect,
    pub power_btn: Option<Rect>,
    pub keymap_card: Rect,
    pub keymap_title: Rect,
    pub keymap_tabs: Rect,
    pub keymap_tab_pills: [Rect; 2],
    pub search_field: Rect,
    pub grid: KeymapGrid,
    pub rows: Vec<RowGeom>,
    pub empty_note: Rect,
}

fn groups_for(ui: &Ui) -> &[Group] {
    match ui.keymap_layout {
        Layout::Sera => &ui.keymap_sera,
        Layout::Power => &ui.keymap_power,
    }
}

pub fn layout(
    m: &Metrics,
    area: Rect,
    scroll: i32,
    ui: &Ui,
    default_layout: Layout,
) -> LayoutsLayout {
    let px = |v: i32| m.px(v);
    let x = area.x;
    let w = area.w;
    let gap = px(14);
    let origin = area.y - scroll;
    let mut y = origin + px(2);
    let ix = x + px(20);
    let iw = w - px(40);

    let layout_card = |y: i32, is_default: bool| {
        let card = Rect::new(x, y, w, px(140));
        let title = Rect::new(ix, y + px(16), iw - px(120), px(26));
        let badge = is_default.then(|| Rect::new(x + w - px(20) - px(92), y + px(16), px(92), px(26)));
        let btn = (!is_default).then(|| Rect::new(x + w - px(20) - px(112), y + px(90), px(112), px(34)));
        (card, title, badge, btn)
    };

    let (sera_card, sera_title, sera_badge, sera_btn) =
        layout_card(y, default_layout == Layout::Sera);
    let sera_sample_y = y + px(48);
    let sera_desc = Rect::new(ix, y + px(92), iw - px(126), px(38));
    y += px(140) + gap;

    let (power_card, power_title, power_badge, power_btn) =
        layout_card(y, default_layout == Layout::Power);
    let power_sample_y = y + px(48);
    let power_desc = Rect::new(ix, y + px(92), iw - px(126), px(38));
    y += px(140) + gap;

    // Key map card.
    let keymap_title = Rect::new(ix, y + px(16), px(220), px(26));
    let keymap_tabs = Rect::new(x + w - px(20) - px(212), y + px(12), px(212), px(34));
    let inner = keymap_tabs.inset(px(4));
    let pw = (inner.w - px(4)) / 2;
    let keymap_tab_pills = [0, 1].map(|i| Rect::new(inner.x + i * (pw + px(4)), inner.y, pw, inner.h));
    let search_field = Rect::new(ix, y + px(54), iw, px(38));
    let rows_y = y + px(106);
    let grid = KeymapGrid::new(m, iw);

    let groups = groups_for(ui);
    let visible = visible_groups(ui);
    let mut rows = Vec::with_capacity(visible.len());
    let mut cursor = rows_y;
    for index in &visible {
        let forms = groups.get(*index).map(|g| g.forms.len()).unwrap_or(0);
        let h = grid.row_height(forms);
        rows.push(RowGeom { y: cursor, h });
        cursor += h;
    }
    let keymap_h = if rows.is_empty() {
        px(106) + px(40)
    } else {
        cursor - y + px(10)
    };
    let keymap_card = Rect::new(x, y, w, keymap_h);
    let empty_note = Rect::new(ix, rows_y, iw, px(28));
    y += keymap_h + px(6);

    LayoutsLayout {
        content_h: y - origin,
        sera_card,
        sera_title,
        sera_badge,
        sera_sample_y,
        sera_desc,
        sera_btn,
        power_card,
        power_title,
        power_badge,
        power_sample_y,
        power_desc,
        power_btn,
        keymap_card,
        keymap_title,
        keymap_tabs,
        keymap_tab_pills,
        search_field,
        grid,
        rows,
        empty_note,
    }
}

pub fn hits(l: &LayoutsLayout) -> Vec<(Hit, Rect)> {
    let mut out = Vec::new();
    if let Some(r) = l.sera_btn {
        out.push((Hit::Layout(Layout::Sera), r));
    }
    if let Some(r) = l.power_btn {
        out.push((Hit::Layout(Layout::Power), r));
    }
    out.push((Hit::KeymapTab(Layout::Sera), l.keymap_tab_pills[0]));
    out.push((Hit::KeymapTab(Layout::Power), l.keymap_tab_pills[1]));
    out.push((Hit::SearchField, l.search_field));
    out
}

/// Indices of the groups visible for the current search and tab.
pub fn visible_groups(ui: &Ui) -> Vec<usize> {
    let source = groups_for(ui);
    source
        .iter()
        .enumerate()
        .filter(|(_, g)| keymap::matches(g, &ui.search))
        .map(|(i, _)| i)
        .collect()
}

pub fn paint(p: &mut Painter, l: &LayoutsLayout, ui: &Ui, session: &Session) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    let default = session.last_amharic();

    // --- SERA card -------------------------------------------------------
    paint_layout_card(
        p,
        l.sera_card,
        l.sera_title,
        l.sera_badge,
        l.sera_btn,
        l.sera_sample_y,
        l.sera_desc,
        "Phonetic (SERA)",
        "selam",
        "ሰላም",
        &format!(
            "{} rules. Type as it sounds, derived from GFF Amharic 3.3 (MIT).",
            ui.sera_rules
        ),
        Layout::Sera,
        default == Layout::Sera,
        ui.hover_amount(Hit::Layout(Layout::Sera)),
    );
    // --- Power Ge'ez card ------------------------------------------------
    paint_layout_card(
        p,
        l.power_card,
        l.power_title,
        l.power_badge,
        l.power_btn,
        l.power_sample_y,
        l.power_desc,
        "Power Ge'ez",
        "slame",
        "ሰላም",
        &format!(
            "{} rules. One key per order, derived from SIL Power Ge'ez (MIT).",
            ui.power_rules
        ),
        Layout::Power,
        default == Layout::Power,
        ui.hover_amount(Hit::Layout(Layout::Power)),
    );

    // --- Key map ---------------------------------------------------------
    card(p, &m, l.keymap_card);
    p.text(l.keymap_title, "Key map", FontKind::H2, theme::TEXT, Align::Left);
    let selected = if ui.keymap_layout == Layout::Sera { 0 } else { 1 };
    segmented(
        p,
        &m,
        l.keymap_tabs,
        &l.keymap_tab_pills,
        &["SERA", "Power"],
        Some(selected),
        ui.keymap_pos(),
        |i| {
            let layout = if i == 0 { Layout::Sera } else { Layout::Power };
            ui.hover_amount(Hit::KeymapTab(layout))
        },
        &[theme::ACCENT, theme::AMBER],
    );

    // Search field.
    let focused = ui.search_focus;
    let search_hover = ui.hover_amount(Hit::SearchField);
    if focused {
        p.outlined(l.search_field, px(10), theme::FIELD, theme::ACCENT);
    } else {
        let border = theme::mix(theme::BORDER, theme::MUTED, search_hover);
        let fill = theme::mix(theme::FIELD, theme::CONTROL, 0.25 * search_hover);
        p.outlined(l.search_field, px(10), fill, border);
    }
    let text_rect = Rect::new(
        l.search_field.x + px(12),
        l.search_field.y,
        l.search_field.w - px(24),
        l.search_field.h,
    );
    if ui.search.is_empty() {
        p.text(
            text_rect,
            "Search keys or characters (try s, ሰ or kwa)",
            FontKind::Body,
            theme::FAINT,
            Align::Left,
        );
    } else {
        p.text(text_rect, &ui.search, FontKind::Body, theme::TEXT, Align::Left);
    }
    if focused && ui.caret_on {
        let width = if ui.search.is_empty() {
            0
        } else {
            p.text_width(&ui.search, FontKind::Body)
        };
        let caret_x = (l.search_field.x + px(12) + width + px(2))
            .clamp(l.search_field.x + px(8), l.search_field.right() - px(12));
        p.fill(
            Rect::new(caret_x, l.search_field.y + px(9), px(2), l.search_field.h - px(18)),
            theme::ACCENT,
        );
    }

    // Rows.
    let groups = groups_for(ui);
    let visible = visible_groups(ui);
    if visible.is_empty() {
        p.text(
            l.empty_note,
            "No keys match that search.",
            FontKind::Body,
            theme::MUTED,
            Align::Left,
        );
        return;
    }
    let grid = l.grid;
    let ix = l.keymap_card.x + px(20);
    let iw = l.keymap_card.w - px(40);
    for (row_index, group_index) in visible.iter().enumerate() {
        let Some(group) = groups.get(*group_index) else {
            continue;
        };
        let Some(geom) = l.rows.get(row_index) else {
            continue;
        };
        let row = Rect::new(ix, geom.y, iw, geom.h);
        let cap = Rect::new(
            row.x,
            row.y + (row.h - grid.key_h) / 2,
            grid.key_w,
            grid.key_h,
        );
        p.outlined(cap, px(6), theme::CONTROL, theme::BORDER);
        p.text(cap, &group.key.to_string(), FontKind::Bold, theme::TEXT, Align::Center);

        let chips_x = row.x + grid.key_w + grid.key_gap;
        let avail = (row.right() - chips_x).max(0);
        if avail <= 0 {
            continue;
        }
        let saved = p.clip(Rect::new(chips_x, row.y, avail, row.h));
        for (j, (seq, out)) in group.forms.iter().enumerate() {
            let line = j / grid.per_row;
            let col = j % grid.per_row;
            let chip = Rect::new(
                chips_x + col as i32 * (grid.chip_w + grid.gap),
                row.y + grid.pad_y + line as i32 * (grid.chip_h + grid.gap),
                grid.chip_w,
                grid.chip_h,
            );
            p.round(chip, px(7), theme::CARD_RAISED);
            p.text(
                Rect::new(chip.x + px(6), chip.y, px(28), chip.h),
                seq,
                FontKind::Small,
                theme::MUTED,
                Align::Left,
            );
            p.text(
                Rect::new(chip.x + px(32), chip.y, chip.w - px(36), chip.h),
                out,
                FontKind::EthiopicSmall,
                theme::TEXT,
                Align::Center,
            );
        }
        p.restore_clip(saved);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_layout_card(
    p: &mut Painter,
    card_rect: Rect,
    title_rect: Rect,
    badge_rect: Option<Rect>,
    button_rect: Option<Rect>,
    sample_y: i32,
    desc: Rect,
    name: &str,
    sample_keys: &str,
    sample_out: &str,
    description: &str,
    layout: Layout,
    is_default: bool,
    hovered: f32,
) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    let accent = crate::ui::pages::layout_color(layout);
    let soft = crate::ui::pages::layout_soft(layout);
    card(p, &m, card_rect);
    p.text(title_rect, name, FontKind::H2, theme::TEXT, Align::Left);
    if let Some(b) = badge_rect {
        p.round(b, b.h / 2, soft);
        p.text(b, "DEFAULT", FontKind::Small, accent, Align::Center);
    }
    // Sample: keycap sequence, arrow, Ethiopic output.
    let cap_h = px(28);
    let end_x = keycaps(
        p,
        &m,
        card_rect.x + px(20),
        sample_y,
        cap_h,
        &[sample_keys.to_string()],
        false,
    );
    p.text(
        Rect::new(end_x + px(2), sample_y, px(22), cap_h),
        "→",
        FontKind::Body,
        theme::FAINT,
        Align::Center,
    );
    p.text(
        Rect::new(end_x + px(24), sample_y - px(2), px(200), cap_h + px(4)),
        sample_out,
        FontKind::Ethiopic,
        theme::TEXT,
        Align::Left,
    );
    p.paragraph(desc, description, FontKind::Small, theme::MUTED);
    if !is_default {
        if let Some(btn) = button_rect {
            button(p, &m, btn, "Make default", ButtonStyle::Secondary, hovered);
        }
    }
}
