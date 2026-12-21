//! The control panel's user interface: state, layout dispatch, painting and
//! click handling. Windows shell code lives in `crate::win::panel`.
//!
//! Layout is computed during paint and the rectangle of every clickable
//! element is kept in [`Ui::hits`]; mouse and keyboard handlers consult that
//! list, so hit-testing can never drift from what is on screen.

pub mod anim;
pub mod keymap;
pub mod pages;
pub mod paint;
pub mod preview;
pub mod record;
pub mod theme;

use std::path::Path;
use std::time::Instant;

use keyboard_core::Profile;
use windows::Win32::Foundation::HWND;

use crate::session::{Layout, Mode, Session};
use crate::settings::{Settings, MAX_COMMIT_DELAY_MS, MIN_COMMIT_DELAY_MS};
use pages::chrome;
use paint::{Align, Rect};
use theme::{FontKind, Metrics};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    General,
    Layouts,
    Hotkey,
    Behavior,
    About,
}

pub const PAGES: [Page; 5] = [
    Page::General,
    Page::Layouts,
    Page::Hotkey,
    Page::Behavior,
    Page::About,
];

impl Page {
    pub fn index(self) -> usize {
        match self {
            Page::General => 0,
            Page::Layouts => 1,
            Page::Hotkey => 2,
            Page::Behavior => 3,
            Page::About => 4,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Layouts => "Layouts",
            Page::Hotkey => "Hotkey",
            Page::Behavior => "Behavior",
            Page::About => "About",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::General => "Choose what FidelKeys types, and try both layouts side by side.",
            Page::Layouts => "The two Amharic layouts and every key they know.",
            Page::Hotkey => "The global shortcut that switches between English and Amharic.",
            Page::Behavior => "Fine-tune timing, notifications and startup.",
            Page::About => "Version, privacy and the settings file.",
        }
    }
}

/// Every clickable thing in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hit {
    Nav(Page),
    Mode(Mode),
    Layout(Layout),
    KeymapTab(Layout),
    TryIt,
    ClearPreview,
    HotkeyEdit,
    HotkeyReset,
    RecordCancel,
    SearchField,
    DelaySlider,
    ToggleClick,
    ToggleNotify,
    ToggleStartup,
    OpenFolder,
    OpenSettingsFile,
}

impl Hit {
    /// Can the keyboard Tab key land here?
    pub fn focusable(self) -> bool {
        !matches!(self, Hit::TryIt | Hit::SearchField)
    }
}

/// What the Windows layer should do after a click or key press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    Navigate(Page),
    SetMode(Mode),
    SetDefaultLayout(Layout),
    SetKeymapLayout(Layout),
    SetDelay(u32),
    BeginRecord,
    CancelRecord,
    ResetHotkey,
    ClearPreview,
    ToggleNotify,
    ToggleClickCommit,
    ToggleStartup,
    OpenFolder,
    OpenSettingsFile,
}

/// How the keyboard hook must treat keys while the panel is focused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    /// Normal typing rules: the panel is not focused, or no field wants keys.
    None,
    /// Feed keys to the Try-it preview and swallow them.
    Preview,
    /// Pass every key through so the panel's hotkey recorder sees it.
    Recorder,
    /// Pass keys through untouched so a text field (the key-map search box)
    /// receives the raw characters, whatever mode FidelKeys is in.
    Raw,
}

pub struct View<'a> {
    pub session: &'a Session,
    pub settings: &'a Settings,
    pub version: &'a str,
    pub settings_path: Option<&'a Path>,
}

pub struct Ui {
    pub hwnd: HWND,
    pub page: Page,
    pub preview: preview::Preview,
    pub recorder: record::Recorder,
    pub keymap_layout: Layout,
    pub keymap_sera: Vec<keymap::Group>,
    pub keymap_power: Vec<keymap::Group>,
    pub sera_rules: usize,
    pub power_rules: usize,
    pub search: String,
    pub search_focus: bool,
    pub preview_focus: bool,
    pub hover: Option<Hit>,
    pub pressed: Option<Hit>,
    pub key_focus: Option<Hit>,
    pub scroll: [i32; 5],
    pub content_h: [i32; 5],
    /// Clickable rectangles recorded during the last paint.
    pub hits: Vec<(Hit, Rect)>,
    /// Height of the scrolling content viewport from the last paint.
    pub viewport: i32,
    /// The delay slider's rectangle from the last paint (drag handling).
    pub delay_slider: Rect,
    pub dragging_delay: bool,
    pub caret_on: bool,
    pub dpi: u32,
    pub startup_error: Option<String>,
    /// Direct2D/DirectWrite resources, created lazily on the first paint.
    gfx: Option<paint::Gfx>,
    /// Eased selection, toggle, hover and page transitions.
    anim: anim::AnimState,
    /// True when the user asked Windows to reduce animations.
    pub reduce_motion: bool,
    /// Whether a Direct2D failure has already been reported to the user.
    pub gfx_failure_reported: bool,
    started: Instant,
    last_amharic: Layout,
}

/// What the Windows layer has to do after a paint pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PaintOutcome {
    /// Some transition is still running, so keep the animation timer going.
    pub animating: bool,
    /// The Direct2D target was lost; invalidate once to recreate it.
    pub repaint: bool,
    /// Direct2D could not draw at all (already reported to the user once).
    pub failed: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        let sera = Profile::sera_phonetic();
        let power = Profile::power_geez();
        Self {
            hwnd: HWND::default(),
            page: Page::General,
            preview: preview::Preview::new(),
            recorder: record::Recorder::new(),
            keymap_layout: Layout::Sera,
            keymap_sera: keymap::groups(&sera),
            keymap_power: keymap::groups(&power),
            sera_rules: sera.len(),
            power_rules: power.len(),
            search: String::new(),
            search_focus: false,
            preview_focus: false,
            hover: None,
            pressed: None,
            key_focus: None,
            scroll: [0; 5],
            content_h: [0; 5],
            hits: Vec::new(),
            viewport: 0,
            delay_slider: Rect::default(),
            dragging_delay: false,
            caret_on: true,
            dpi: 96,
            startup_error: None,
            gfx: None,
            anim: anim::AnimState::new(),
            reduce_motion: false,
            gfx_failure_reported: false,
            started: Instant::now(),
            last_amharic: Layout::Sera,
        }
    }

    fn now_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    /// Animated position of the sidebar selection (page index, fractional).
    pub fn sidebar_pos(&self) -> f32 {
        self.anim.snapshot.sidebar
    }

    /// Animated position of the active-mode segmented pill (0..2).
    pub fn mode_pos(&self) -> f32 {
        self.anim.snapshot.mode
    }

    /// Animated position of the default-layout segmented pill (0..1).
    pub fn layout_pos(&self) -> f32 {
        self.anim.snapshot.layout
    }

    /// Animated position of the key-map tab pill (0..1).
    pub fn keymap_pos(&self) -> f32 {
        self.anim.snapshot.keymap
    }

    /// Animated amount (0..1) of a toggle switch.
    pub fn toggle_pos(&self, index: usize) -> f32 {
        self.anim.snapshot.toggles.get(index).copied().unwrap_or(0.0)
    }

    /// Animated hover/press amount (0..1) of a clickable element.
    pub fn hover_amount(&self, hit: Hit) -> f32 {
        self.anim.hover_amount(hit)
    }

    /// Animated entrance progress (0..1) of the current page.
    pub fn page_enter(&self) -> f32 {
        self.anim.snapshot.page_in
    }

    fn sync_animations(&mut self, view: &View) {
        let now = self.now_ms();
        let mode = match view.session.mode() {
            Mode::English => 0,
            Mode::Sera => 1,
            Mode::Power => 2,
        };
        let layout = match view.session.last_amharic() {
            Layout::Sera => 0,
            Layout::Power => 1,
        };
        let keymap = match self.keymap_layout {
            Layout::Sera => 0,
            Layout::Power => 1,
        };
        let targets = anim::Targets {
            page: self.page,
            sidebar: self.page.index(),
            mode,
            layout,
            keymap,
            toggles: [
                view.settings.commit_on_click,
                view.settings.notify_on_switch,
                view.settings.start_with_windows,
            ],
        };
        self.anim.update(
            now,
            self.reduce_motion,
            targets,
            self.hover,
            self.pressed,
        );
    }

    pub fn metrics(&self) -> Metrics {
        Metrics::new(self.dpi)
    }

    /// Called when the window is shown: drop transient interaction state.
    pub fn on_show(&mut self) {
        self.hover = None;
        self.pressed = None;
        self.dragging_delay = false;
        self.recorder.cancel();
    }

    /// The remembered Amharic layout from the last paint (used to build the
    /// Layouts page before drawing it).
    pub fn last_amharic(&self) -> Layout {
        self.last_amharic
    }

    /// How the keyboard hook should treat a key right now.
    pub fn capture(&self, panel_foreground: bool) -> Capture {
        if !panel_foreground {
            return Capture::None;
        }
        if self.recorder.is_recording() {
            Capture::Recorder
        } else if self.search_focus && self.page == Page::Layouts {
            Capture::Raw
        } else if self.preview_focus && self.page == Page::General {
            Capture::Preview
        } else {
            Capture::None
        }
    }

    // -- Hit testing ------------------------------------------------------

    pub fn hit_test(&self, x: i32, y: i32) -> Option<Hit> {
        self.hits
            .iter()
            .rev()
            .find(|(_, r)| r.contains(x, y))
            .map(|(h, _)| *h)
    }

    pub fn hit_rect(&self, hit: Hit) -> Option<Rect> {
        self.hits.iter().find(|(h, _)| *h == hit).map(|(_, r)| *r)
    }

    pub fn update_hover(&mut self, x: i32, y: i32) -> bool {
        let hit = self.hit_test(x, y);
        if hit != self.hover {
            self.hover = hit;
            true
        } else {
            false
        }
    }

    // -- Clicking ---------------------------------------------------------

    /// A left-button press at client coordinates. Returns what to apply.
    pub fn click(&mut self, x: i32, y: i32) -> Action {
        let hit = self.hit_test(x, y);
        self.pressed = hit;
        self.key_focus = None;
        self.dispatch(hit, Some(x))
    }

    /// Release of the left button: ends a slider drag.
    pub fn release(&mut self, x: i32) -> Action {
        self.pressed = None;
        if self.dragging_delay {
            self.dragging_delay = false;
            return Action::SetDelay(self.delay_from_x(x));
        }
        Action::None
    }

    /// Mouse movement while the button is held: drag the delay slider.
    pub fn drag(&mut self, x: i32) -> Action {
        if self.dragging_delay {
            Action::SetDelay(self.delay_from_x(x))
        } else {
            Action::None
        }
    }

    fn delay_from_x(&self, x: i32) -> u32 {
        pages::behavior::delay_at(self.delay_slider, x)
    }

    fn dispatch(&mut self, hit: Option<Hit>, x: Option<i32>) -> Action {
        if self.recorder.is_recording() && hit != Some(Hit::RecordCancel) {
            self.recorder.cancel();
            return Action::CancelRecord;
        }
        // Clicking anywhere except the box itself leaves a text box, the same
        // way a normal form behaves.
        if !matches!(hit, Some(Hit::TryIt) | Some(Hit::ClearPreview)) {
            self.preview_focus = false;
        }
        if !matches!(hit, Some(Hit::SearchField) | Some(Hit::KeymapTab(_))) {
            self.search_focus = false;
        }
        match hit {
            Some(Hit::Nav(page)) => {
                self.page = page;
                self.search_focus = false;
                self.preview_focus = false;
                Action::Navigate(page)
            }
            Some(Hit::Mode(mode)) => {
                self.preview_focus = false;
                self.search_focus = false;
                Action::SetMode(mode)
            }
            Some(Hit::Layout(layout)) => Action::SetDefaultLayout(layout),
            Some(Hit::KeymapTab(layout)) => {
                self.keymap_layout = layout;
                Action::SetKeymapLayout(layout)
            }
            Some(Hit::TryIt) => {
                self.preview_focus = true;
                self.search_focus = false;
                Action::None
            }
            Some(Hit::ClearPreview) => {
                self.preview.clear();
                Action::ClearPreview
            }
            Some(Hit::SearchField) => {
                self.search_focus = true;
                self.preview_focus = false;
                Action::None
            }
            Some(Hit::HotkeyEdit) => {
                self.recorder.begin();
                self.preview_focus = false;
                self.search_focus = false;
                self.key_focus = None;
                Action::BeginRecord
            }
            Some(Hit::HotkeyReset) => Action::ResetHotkey,
            Some(Hit::RecordCancel) => {
                self.recorder.cancel();
                Action::CancelRecord
            }
            Some(Hit::DelaySlider) => {
                self.dragging_delay = true;
                let x = x.unwrap_or(self.delay_slider.x);
                Action::SetDelay(self.delay_from_x(x))
            }
            Some(Hit::ToggleClick) => Action::ToggleClickCommit,
            Some(Hit::ToggleNotify) => Action::ToggleNotify,
            Some(Hit::ToggleStartup) => Action::ToggleStartup,
            Some(Hit::OpenFolder) => Action::OpenFolder,
            Some(Hit::OpenSettingsFile) => Action::OpenSettingsFile,
            None => {
                self.preview_focus = false;
                self.search_focus = false;
                Action::None
            }
        }
    }

    // -- Keyboard ---------------------------------------------------------

    /// Move the keyboard focus to the next (or previous) focusable element.
    pub fn focus_next(&mut self, back: bool) -> bool {
        let list: Vec<Hit> = self
            .hits
            .iter()
            .filter(|(h, _)| h.focusable())
            .map(|(h, _)| *h)
            .collect();
        if list.is_empty() {
            return false;
        }
        let next = match self.key_focus.and_then(|f| list.iter().position(|h| *h == f)) {
            Some(i) if back => (i + list.len() - 1) % list.len(),
            Some(i) => (i + 1) % list.len(),
            None if back => list.len() - 1,
            None => 0,
        };
        self.preview_focus = false;
        self.search_focus = false;
        self.key_focus = Some(list[next]);
        true
    }

    /// Enter or Space on the focused element.
    pub fn activate_focus(&mut self) -> Action {
        match self.key_focus {
            Some(hit) => self.dispatch(Some(hit), None),
            None => Action::None,
        }
    }

    /// Left/Right on the focused delay slider.
    pub fn nudge_focus(&mut self, direction: i32, settings: &Settings) -> Action {
        if self.key_focus == Some(Hit::DelaySlider) {
            let value = (settings.commit_delay() as i32 + direction * 50)
                .clamp(MIN_COMMIT_DELAY_MS as i32, MAX_COMMIT_DELAY_MS as i32) as u32;
            return Action::SetDelay(value);
        }
        Action::None
    }

    /// Scroll the current page by `delta` pixels.
    pub fn scroll_by(&mut self, delta: i32) -> bool {
        let idx = self.page.index();
        let max = (self.content_h[idx] - self.viewport).max(0);
        let next = (self.scroll[idx] + delta).clamp(0, max);
        let changed = next != self.scroll[idx];
        self.scroll[idx] = next;
        changed
    }

    // -- Painting ---------------------------------------------------------

    /// Paint the whole window, record hit rectangles and report whether an
    /// animation is still running afterwards.
    pub fn paint_window(
        &mut self,
        hwnd: HWND,
        width: i32,
        height: i32,
        view: &View,
    ) -> PaintOutcome {
        let m = self.metrics();
        self.sync_animations(view);
        self.hits.clear();
        self.last_amharic = view.session.last_amharic();

        let mut gfx = self.gfx.take();
        let (painted, repaint, failed) = paint::paint_window(&mut gfx, hwnd, width, height, m, |p| {
            p.fill(Rect::new(0, 0, width, height), theme::BG);

            // Sidebar.
            let side = chrome::sidebar(&m, width, height);
            chrome::paint_sidebar(p, &side, self, view.session);
            for (i, page) in PAGES.iter().enumerate() {
                self.hits.push((Hit::Nav(*page), side.nav[i]));
            }

            // Header.
            let (title, sub) = chrome::header(&m, width);
            p.text(title, self.page.title(), FontKind::H1, theme::TEXT, Align::Left);
            p.text(sub, self.page.subtitle(), FontKind::Small, theme::MUTED, Align::Left);

            // Content viewport with the page scrolled inside it.
            let area = chrome::content_area(&m, width, height);
            self.viewport = area.h;
            let idx = self.page.index();
            let max_scroll = (self.content_h[idx] - area.h).max(0);
            self.scroll[idx] = self.scroll[idx].clamp(0, max_scroll);
            let scroll = self.scroll[idx];

            let enter = self.page_enter();
            let fading = enter < 0.999;
            if fading {
                p.push_layer(
                    Rect::new(0, area.y - 4, width, (height - area.y + 4).max(1)),
                    enter,
                );
                p.set_translate(0.0, (1.0 - enter) * 10.0);
            }
            let saved = p.clip(Rect::new(0, area.y - 2, width, height - area.y + 2));

            let content_h = match self.page {
                Page::General => {
                    let l = pages::general::layout(&m, area, scroll);
                    pages::general::paint(p, &l, self, view);
                    self.hits.extend(pages::general::hits(&l));
                    self.delay_slider = Rect::default();
                    l.content_h
                }
                Page::Layouts => {
                    let l = pages::layouts::layout(
                        &m,
                        area,
                        scroll,
                        self,
                        view.session.last_amharic(),
                    );
                    pages::layouts::paint(p, &l, self, view.session);
                    self.hits.extend(pages::layouts::hits(&l));
                    self.delay_slider = Rect::default();
                    l.content_h
                }
                Page::Hotkey => {
                    let l = pages::hotkey::layout(&m, area, scroll);
                    pages::hotkey::paint(p, &l, self, view.session);
                    self.hits
                        .extend(pages::hotkey::hits(&l, self.recorder.is_recording()));
                    self.delay_slider = Rect::default();
                    l.content_h
                }
                Page::Behavior => {
                    let l = pages::behavior::layout(&m, area, scroll);
                    pages::behavior::paint(p, &l, self, view);
                    self.hits.extend(pages::behavior::hits(&l, &m));
                    self.delay_slider = l.slider;
                    l.content_h
                }
                Page::About => {
                    let l = pages::about::layout(&m, area, scroll);
                    pages::about::paint(p, &l, self, view);
                    self.hits.extend(pages::about::hits(&l));
                    self.delay_slider = Rect::default();
                    l.content_h
                }
            };

            // Keyboard focus ring.
            if let Some(hit) = self.key_focus {
                if let Some(rect) = self.hit_rect_for_ring(hit) {
                    pages::focus_ring(p, &m, rect, true);
                }
            }
            p.restore_clip(saved);
            if fading {
                p.set_translate(0.0, 0.0);
                p.pop_layer();
            }

            self.content_h[idx] = content_h;
            chrome::paint_scrollbar(p, &m, area, content_h, self.scroll[idx]);
        });
        self.gfx = gfx;

        if !painted {
            return PaintOutcome {
                failed,
                ..PaintOutcome::default()
            };
        }
        PaintOutcome {
            animating: self.anim.is_animating(self.now_ms()),
            repaint,
            failed: false,
        }
    }

    fn hit_rect_for_ring(&self, hit: Hit) -> Option<Rect> {
        self.hits.iter().find(|(h, _)| *h == hit).map(|(_, r)| *r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_routes_keys_only_while_the_panel_is_foreground() {
        let mut ui = Ui::new();
        assert_eq!(ui.capture(false), Capture::None);
        assert_eq!(ui.capture(true), Capture::None);

        ui.preview_focus = true;
        assert_eq!(ui.capture(true), Capture::Preview);
        assert_eq!(ui.capture(false), Capture::None);

        ui.page = Page::Layouts;
        assert_eq!(ui.capture(true), Capture::None);
        ui.search_focus = true;
        assert_eq!(ui.capture(true), Capture::Raw);

        ui.recorder.begin();
        assert_eq!(ui.capture(true), Capture::Recorder);
        assert_eq!(ui.capture(false), Capture::None);
    }

    #[test]
    fn preview_box_is_only_live_on_the_general_page() {
        let mut ui = Ui::new();
        ui.preview_focus = true;
        ui.page = Page::Behavior;
        assert_eq!(ui.capture(true), Capture::None);
        ui.page = Page::General;
        assert_eq!(ui.capture(true), Capture::Preview);
    }
}
