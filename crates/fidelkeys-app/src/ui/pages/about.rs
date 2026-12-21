//! About page: version, privacy statement, settings file shortcuts.

use crate::ui::pages::{bullets, button, card, ButtonStyle};
use crate::ui::paint::{Align, Painter, Rect};
use crate::ui::theme::{self, FontKind, Metrics};
use crate::ui::{Hit, Ui, View};

pub struct AboutLayout {
    pub content_h: i32,
    pub hero_card: Rect,
    pub mark: Rect,
    pub name: Rect,
    pub version: Rect,
    pub tagline: Rect,
    pub privacy_card: Rect,
    pub privacy_label: Rect,
    pub privacy_body: Rect,
    pub settings_card: Rect,
    pub settings_label: Rect,
    pub path: Rect,
    pub btn_folder: Rect,
    pub btn_file: Rect,
    pub footer: Rect,
}

pub const PRIVACY: &[&str] = &[
    "No network calls of any kind. The release build contains no networking code.",
    "Nothing you type is logged, stored or sent anywhere.",
    "settings.txt holds only the active mode, the last Amharic layout, your hotkey and the panel preferences you change here.",
];

pub fn layout(m: &Metrics, area: Rect, scroll: i32) -> AboutLayout {
    let px = |v: i32| m.px(v);
    let x = area.x;
    let w = area.w;
    let gap = px(14);
    let origin = area.y - scroll;
    let mut y = origin + px(2);
    let ix = x + px(20);
    let iw = w - px(40);

    let hero_card = Rect::new(x, y, w, px(124));
    let mark = Rect::new(ix, y + px(24), px(44), px(44));
    let name = Rect::new(ix + px(58), y + px(20), iw - px(58), px(32));
    let version = Rect::new(ix + px(58), y + px(52), iw - px(58), px(18));
    let tagline = Rect::new(ix, y + px(84), iw, px(22));
    y += px(124) + gap;

    let privacy_card = Rect::new(x, y, w, px(180));
    let privacy_label = Rect::new(ix, y + px(18), iw, px(16));
    let privacy_body = Rect::new(ix, y + px(46), iw, px(120));
    y += px(180) + gap;

    let settings_card = Rect::new(x, y, w, px(152));
    let settings_label = Rect::new(ix, y + px(18), iw, px(16));
    let path = Rect::new(ix, y + px(42), iw, px(22));
    let btn_folder = Rect::new(ix, y + px(82), px(124), px(40));
    let btn_file = Rect::new(ix + px(136), y + px(82), px(168), px(40));
    y += px(152) + gap;

    let footer = Rect::new(ix, y, iw, px(38));
    y += px(38) + px(6);

    AboutLayout {
        content_h: y - origin,
        hero_card,
        mark,
        name,
        version,
        tagline,
        privacy_card,
        privacy_label,
        privacy_body,
        settings_card,
        settings_label,
        path,
        btn_folder,
        btn_file,
        footer,
    }
}

pub fn hits(l: &AboutLayout) -> Vec<(Hit, Rect)> {
    vec![
        (Hit::OpenFolder, l.btn_folder),
        (Hit::OpenSettingsFile, l.btn_file),
    ]
}

pub fn paint(p: &mut Painter, l: &AboutLayout, ui: &Ui, view: &View) {
    let m = p.m;

    // Hero.
    card(p, &m, l.hero_card);
    p.round(l.mark, m.px(10), theme::ACCENT);
    p.text(l.mark, "ፊ", FontKind::Ethiopic, theme::ON_ACCENT, Align::Center);
    p.text(l.name, "FidelKeys", FontKind::H1, theme::TEXT, Align::Left);
    p.text(
        l.version,
        &format!("Version {}", view.version),
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );
    p.text(
        l.tagline,
        "Type Amharic on a normal US QWERTY keyboard, in any Windows app.",
        FontKind::Body,
        theme::MUTED,
        Align::Left,
    );

    // Privacy.
    card(p, &m, l.privacy_card);
    p.text(l.privacy_label, "PRIVACY", FontKind::Small, theme::MUTED, Align::Left);
    bullets(p, &m, l.privacy_body, PRIVACY, theme::MUTED);

    // Settings file.
    card(p, &m, l.settings_card);
    p.text(l.settings_label, "SETTINGS FILE", FontKind::Small, theme::MUTED, Align::Left);
    let path = view
        .settings_path
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(APPDATA is not set)".to_string());
    p.text(l.path, &path, FontKind::Mono, theme::MUTED, Align::Left);
    button(
        p,
        &m,
        l.btn_folder,
        "Open folder",
        ButtonStyle::Secondary,
        ui.hover_amount(Hit::OpenFolder),
    );
    button(
        p,
        &m,
        l.btn_file,
        "Open settings.txt",
        ButtonStyle::Secondary,
        ui.hover_amount(Hit::OpenSettingsFile),
    );

    p.paragraph(
        l.footer,
        "Layouts derived from GFF Amharic 3.3 and SIL Power Ge'ez (both MIT licensed). See THIRD_PARTY_NOTICES.md.",
        FontKind::Small,
        theme::FAINT,
    );
}
