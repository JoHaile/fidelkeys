//! Hotkey page: shows the active shortcut and records a new one.

use crate::session::Session;
use crate::ui::pages::{bullets, button, card, keycaps, ButtonStyle};
use crate::ui::paint::{Align, Painter, Rect};
use crate::ui::record::RecordState;
use crate::ui::theme::{self, FontKind, Metrics};
use crate::ui::{Hit, Ui};

pub struct HotkeyLayout {
    pub content_h: i32,
    pub main_card: Rect,
    pub main_label: Rect,
    pub status_badge: Rect,
    pub caps_band: Rect,
    pub message: Rect,
    pub btn_primary: Rect,
    pub btn_reset: Rect,
    pub tips_card: Rect,
    pub tips_label: Rect,
    pub tips_body: Rect,
}

pub fn layout(m: &Metrics, area: Rect, scroll: i32) -> HotkeyLayout {
    let px = |v: i32| m.px(v);
    let x = area.x;
    let w = area.w;
    let gap = px(14);
    let origin = area.y - scroll;
    let y = origin + px(2);
    let ix = x + px(20);
    let iw = w - px(40);

    let main_card = Rect::new(x, y, w, px(212));
    let main_label = Rect::new(ix, y + px(18), iw - px(130), px(16));
    let status_badge = Rect::new(x + w - px(20) - px(120), y + px(14), px(120), px(26));
    let caps_band = Rect::new(ix, y + px(50), iw, px(48));
    let message = Rect::new(ix, y + px(108), iw, px(38));
    let btn_primary = Rect::new(ix, y + px(156), px(128), px(40));
    let btn_reset = Rect::new(ix + px(140), y + px(156), px(156), px(40));

    let tips_y = y + px(212) + gap;
    let tips_card = Rect::new(x, tips_y, w, px(260));
    let tips_label = Rect::new(ix, tips_y + px(18), iw, px(16));
    let tips_body = Rect::new(ix, tips_y + px(46), iw, px(204));
    let end = tips_y + px(260) + px(6);

    HotkeyLayout {
        content_h: end - origin,
        main_card,
        main_label,
        status_badge,
        caps_band,
        message,
        btn_primary,
        btn_reset,
        tips_card,
        tips_label,
        tips_body,
    }
}

pub fn hits(l: &HotkeyLayout, recording: bool) -> Vec<(Hit, Rect)> {
    if recording {
        vec![(Hit::RecordCancel, l.btn_primary)]
    } else {
        vec![
            (Hit::HotkeyEdit, l.btn_primary),
            (Hit::HotkeyReset, l.btn_reset),
        ]
    }
}

pub const TIPS: &[&str] = &[
    "The shortcut needs at least one of Ctrl, Alt or Win. Shift alone, or a bare key, would swallow normal typing.",
    "The shortcut is swallowed when pressed and never types a character into the app you are in.",
    "Alt works, but Alt + letter can open menus in some apps. Ctrl + Shift + a letter is the safest choice.",
    "Windows keeps some combinations for itself: Win+L, Win+D, Win+E, Win+R, Win+I, Win+X, Win+S, Win+A, Win+Space, Alt+F4, Alt+Space, Ctrl+Esc, Ctrl+Shift+Esc.",
];

pub fn paint(p: &mut Painter, l: &HotkeyLayout, ui: &Ui, session: &Session) {
    let m = p.m;
    let px = |v: i32| m.px(v);
    let hotkey = session.hotkey();
    let recording = ui.recorder.is_recording();

    card(p, &m, l.main_card);
    p.text(
        l.main_label,
        if recording {
            "RECORDING A NEW SHORTCUT"
        } else {
            "CURRENT SHORTCUT"
        },
        FontKind::Small,
        theme::MUTED,
        Align::Left,
    );
    let (badge_text, badge_fill, badge_text_color) = if recording {
        ("RECORDING", theme::AMBER_SOFT, theme::WARN)
    } else {
        ("ACTIVE", theme::ACCENT_SOFT, theme::ACCENT)
    };
    p.round(l.status_badge, l.status_badge.h / 2, badge_fill);
    p.text(
        l.status_badge,
        badge_text,
        FontKind::Small,
        badge_text_color,
        Align::Center,
    );

    let big_h = px(46);
    let message: String;
    let mut message_color = theme::MUTED;
    if recording {
        // Show the modifiers held so far plus a placeholder for the key.
        let held = &ui.recorder.held;
        let mut caps: Vec<String> = Vec::new();
        if held.ctrl {
            caps.push("Ctrl".to_string());
        }
        if held.alt {
            caps.push("Alt".to_string());
        }
        if held.shift {
            caps.push("Shift".to_string());
        }
        if held.win {
            caps.push("Win".to_string());
        }
        caps.push("…".to_string());
        keycaps(p, &m, l.caps_band.x, l.caps_band.y, big_h, &caps, true);
        match &ui.recorder.state {
            RecordState::Rejected(reason) => {
                message = reason.clone();
                message_color = theme::WARN;
            }
            _ => {
                message = "Press the new shortcut now. Esc cancels and keeps the current one."
                    .to_string();
                message_color = theme::TEXT;
            }
        }
    } else {
        let mut caps: Vec<String> = hotkey
            .modifier_labels()
            .into_iter()
            .map(str::to_string)
            .collect();
        caps.push(hotkey.key_label());
        keycaps(p, &m, l.caps_band.x, l.caps_band.y, big_h, &caps, true);
        match hotkey.warning() {
            Some(warning) => {
                message = format!("Heads up: {warning}");
                message_color = theme::WARN;
            }
            None => {
                message =
                    "Works in every app while FidelKeys is running in the notification area."
                        .to_string();
            }
        }
    }
    p.paragraph(l.message, &message, FontKind::Small, message_color);

    if recording {
        button(
            p,
            &m,
            l.btn_primary,
            "Stop recording",
            ButtonStyle::Secondary,
            ui.hover_amount(Hit::RecordCancel),
        );
    } else {
        button(
            p,
            &m,
            l.btn_primary,
            "Change",
            ButtonStyle::Primary,
            ui.hover_amount(Hit::HotkeyEdit),
        );
        button(
            p,
            &m,
            l.btn_reset,
            "Reset to default",
            ButtonStyle::Secondary,
            ui.hover_amount(Hit::HotkeyReset),
        );
    }

    card(p, &m, l.tips_card);
    p.text(l.tips_label, "GOOD TO KNOW", FontKind::Small, theme::MUTED, Align::Left);
    bullets(p, &m, l.tips_body, TIPS, theme::MUTED);
}
