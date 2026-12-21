//! Small, pure animation helpers for the control panel.
//!
//! Every visual transition is an [`Ease`] driven by a millisecond clock:
//! the panel only asks the window for frames while one is still moving, so
//! idle CPU stays at zero. The Windows "Show animations" setting either
//! keeps the durations below or collapses them to zero.

use std::collections::HashMap;

use crate::ui::{Hit, Page};

pub const SIDEBAR_MS: u32 = 240;
pub const PILL_MS: u32 = 200;
pub const PAGE_MS: u32 = 240;
pub const TOGGLE_MS: u32 = 170;
pub const HOVER_MS: u32 = 130;

/// Ease-out cubic: quick departure, gentle settle.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    1.0 - u * u * u
}

/// A scalar that eases towards a target value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ease {
    from: f32,
    to: f32,
    start: u64,
    dur: u32,
}

impl Ease {
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: 0,
            dur: 0,
        }
    }

    /// Jump to `value` with no animation.
    pub fn set(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.start = 0;
        self.dur = 0;
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    /// Value at `now` (milliseconds on any monotonic clock).
    pub fn value(&self, now: u64) -> f32 {
        if self.dur == 0 || now >= self.start + self.dur as u64 {
            return self.to;
        }
        if now <= self.start {
            return self.from;
        }
        let t = (now - self.start) as f32 / self.dur as f32;
        self.from + (self.to - self.from) * ease_out_cubic(t)
    }

    pub fn is_animating(&self, now: u64) -> bool {
        self.dur > 0
            && (self.from - self.to).abs() > 0.0001
            && now < self.start + self.dur as u64
    }

    /// Head for `to` starting now. A zero duration (or reduced motion)
    /// snaps immediately. Retargeting mid-flight continues from the current
    /// displayed value, so nothing ever jumps.
    pub fn retarget(&mut self, to: f32, now: u64, dur: u32) -> bool {
        if (self.to - to).abs() < 0.0001 {
            return false;
        }
        let current = self.value(now);
        self.from = current;
        self.to = to;
        self.start = now;
        self.dur = dur;
        if dur == 0 || (current - to).abs() < 0.0001 {
            self.from = to;
            self.dur = 0;
        }
        true
    }
}

/// Targets derived from the session, settings and current page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Targets {
    pub page: Page,
    pub sidebar: usize,
    pub mode: usize,
    pub layout: usize,
    pub keymap: usize,
    pub toggles: [bool; 3],
}

/// Values sampled once per frame for the painters.
#[derive(Debug, Clone, Copy)]
pub struct Snapshot {
    pub sidebar: f32,
    pub mode: f32,
    pub layout: f32,
    pub keymap: f32,
    pub page_in: f32,
    pub toggles: [f32; 3],
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            sidebar: 0.0,
            mode: 1.0,
            layout: 0.0,
            keymap: 0.0,
            page_in: 1.0,
            toggles: [0.0; 3],
        }
    }
}

pub struct AnimState {
    sidebar: Ease,
    mode: Ease,
    layout: Ease,
    keymap: Ease,
    page_in: Ease,
    toggles: [Ease; 3],
    hover: HashMap<Hit, Ease>,
    page: Option<Page>,
    initialized: bool,
    now: u64,
    pub snapshot: Snapshot,
}

impl Default for AnimState {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimState {
    pub fn new() -> Self {
        Self {
            sidebar: Ease::new(0.0),
            mode: Ease::new(1.0),
            layout: Ease::new(0.0),
            keymap: Ease::new(0.0),
            page_in: Ease::new(1.0),
            toggles: [Ease::new(0.0); 3],
            hover: HashMap::new(),
            page: None,
            initialized: false,
            now: 0,
            snapshot: Snapshot::default(),
        }
    }

    fn dur(reduce_motion: bool, base: u32) -> u32 {
        if reduce_motion {
            0
        } else {
            base
        }
    }

    pub fn update(
        &mut self,
        now: u64,
        reduce_motion: bool,
        targets: Targets,
        hover: Option<Hit>,
        pressed: Option<Hit>,
    ) {
        self.now = now;
        let sidebar = targets.sidebar as f32;
        let mode = targets.mode as f32;
        let layout = targets.layout as f32;
        let keymap = targets.keymap as f32;
        let toggles = [
            if targets.toggles[0] { 1.0 } else { 0.0 },
            if targets.toggles[1] { 1.0 } else { 0.0 },
            if targets.toggles[2] { 1.0 } else { 0.0 },
        ];

        if !self.initialized {
            self.sidebar.set(sidebar);
            self.mode.set(mode);
            self.layout.set(layout);
            self.keymap.set(keymap);
            self.page_in.set(1.0);
            for (ease, target) in self.toggles.iter_mut().zip(toggles) {
                ease.set(target);
            }
            self.page = Some(targets.page);
            self.initialized = true;
        } else {
            self.sidebar
                .retarget(sidebar, now, Self::dur(reduce_motion, SIDEBAR_MS));
            self.mode.retarget(mode, now, Self::dur(reduce_motion, PILL_MS));
            self.layout
                .retarget(layout, now, Self::dur(reduce_motion, PILL_MS));
            self.keymap
                .retarget(keymap, now, Self::dur(reduce_motion, PILL_MS));
            for (ease, target) in self.toggles.iter_mut().zip(toggles) {
                ease.retarget(target, now, Self::dur(reduce_motion, TOGGLE_MS));
            }
            if self.page != Some(targets.page) {
                self.page = Some(targets.page);
                self.page_in.set(0.0);
                self.page_in
                    .retarget(1.0, now, Self::dur(reduce_motion, PAGE_MS));
            }
        }

        if let Some(hit) = hover {
            self.hover.entry(hit).or_insert_with(|| Ease::new(0.0));
        }
        if let Some(hit) = pressed {
            self.hover.entry(hit).or_insert_with(|| Ease::new(0.0));
        }
        for (hit, ease) in self.hover.iter_mut() {
            let on = Some(*hit) == hover || Some(*hit) == pressed;
            ease.retarget(
                if on { 1.0 } else { 0.0 },
                now,
                Self::dur(reduce_motion, HOVER_MS),
            );
        }
        self.hover
            .retain(|_, ease| ease.target() != 0.0 || ease.is_animating(now));

        self.snapshot = Snapshot {
            sidebar: self.sidebar.value(now),
            mode: self.mode.value(now),
            layout: self.layout.value(now),
            keymap: self.keymap.value(now),
            page_in: self.page_in.value(now),
            toggles: [
                self.toggles[0].value(now),
                self.toggles[1].value(now),
                self.toggles[2].value(now),
            ],
        };
    }

    pub fn hover_amount(&self, hit: Hit) -> f32 {
        self.hover
            .get(&hit)
            .map(|ease| ease.value(self.now))
            .unwrap_or(0.0)
    }

    pub fn is_animating(&self, now: u64) -> bool {
        self.sidebar.is_animating(now)
            || self.mode.is_animating(now)
            || self.layout.is_animating(now)
            || self.keymap.is_animating(now)
            || self.page_in.is_animating(now)
            || self.toggles.iter().any(|ease| ease.is_animating(now))
            || self.hover.values().any(|ease| ease.is_animating(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_snaps_without_animation() {
        let mut ease = Ease::new(0.0);
        ease.set(2.0);
        assert_eq!(ease.value(0), 2.0);
        assert!(!ease.is_animating(0));
    }

    #[test]
    fn ease_interpolates_and_finishes() {
        let mut ease = Ease::new(0.0);
        assert!(ease.retarget(1.0, 100, 200));
        assert_eq!(ease.value(100), 0.0);
        let mid = ease.value(200);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(ease.value(300), 1.0);
        assert!(!ease.is_animating(300));
        assert!(ease.is_animating(150));
    }

    #[test]
    fn retarget_mid_flight_continues_from_current_value() {
        let mut ease = Ease::new(0.0);
        ease.retarget(1.0, 0, 100);
        let mid = ease.value(50);
        assert!(mid > 0.0 && mid < 1.0);
        assert!(ease.retarget(0.0, 50, 100));
        assert_eq!(ease.value(50), mid);
        assert_eq!(ease.value(150), 0.0);
    }

    #[test]
    fn zero_duration_snaps() {
        let mut ease = Ease::new(0.0);
        ease.retarget(1.0, 10, 0);
        assert_eq!(ease.value(10), 1.0);
        assert!(!ease.is_animating(10));
    }

    #[test]
    fn hover_tracks_pointer_and_releases_when_finished() {
        let mut anim = AnimState::new();
        let targets = Targets {
            page: Page::General,
            sidebar: 0,
            mode: 1,
            layout: 0,
            keymap: 0,
            toggles: [false; 3],
        };
        anim.update(0, false, targets, Some(Hit::ToggleClick), None);
        anim.update(130, false, targets, Some(Hit::ToggleClick), None);
        assert_eq!(anim.hover_amount(Hit::ToggleClick), 1.0);
        anim.update(140, false, targets, None, None);
        assert!(anim.hover_amount(Hit::ToggleClick) > 0.0);
        anim.update(300, false, targets, None, None);
        assert_eq!(anim.hover_amount(Hit::ToggleClick), 0.0);
        assert!(anim.hover.is_empty());
    }
}
