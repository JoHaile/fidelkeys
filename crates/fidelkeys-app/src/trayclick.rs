//! Tray-click gate: one physical click on the tray icon advances the mode once.
//!
//! Windows can report a single physical gesture as more than one notification
//! to the icon's callback message:
//!
//! - a fast second press arrives as `WM_LBUTTONDBLCLK` and is followed by its
//!   own `WM_LBUTTONUP`, so a double-click would otherwise toggle twice and
//!   leave the user back in the layout they started in;
//! - a shell that delivers both the legacy `WM_LBUTTONUP` and the newer
//!   `NIN_SELECT` for the same click would do the same.
//!
//! [`ClickGate`] folds those into a single decision. It is pure apart from the
//! clock reading, so the rules are unit-tested without a tray.

use std::time::{Duration, Instant};

/// Two accepted clicks closer together than this are one click.
const DUPLICATE_WINDOW: Duration = Duration::from_millis(120);

/// What the notification area reported for the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// Left click: `WM_LBUTTONUP` (legacy icon) or `NIN_SELECT`/`NIN_KEYSELECT`.
    Click,
    /// A second press inside the system double-click time.
    DoubleClick,
    /// Anything else (right click, balloon click, ...).
    Other,
}

/// Decides which tray notifications count as a real click.
#[derive(Debug, Default)]
pub struct ClickGate {
    last_click: Option<Instant>,
    /// Set by a double-click so the button-up that follows it is not counted
    /// as a second click.
    swallow_next: bool,
}

impl ClickGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed one notification; `true` means "advance the typing mode now".
    pub fn accept(&mut self, event: TrayEvent) -> bool {
        self.accept_at(event, Instant::now())
    }

    /// [`accept`](Self::accept) with an explicit clock reading, for tests.
    pub fn accept_at(&mut self, event: TrayEvent, now: Instant) -> bool {
        match event {
            TrayEvent::DoubleClick => {
                self.swallow_next = true;
                false
            }
            TrayEvent::Click => {
                if self.swallow_next {
                    self.swallow_next = false;
                    return false;
                }
                if let Some(last) = self.last_click {
                    if now.saturating_duration_since(last) < DUPLICATE_WINDOW {
                        return false;
                    }
                }
                self.last_click = Some(now);
                true
            }
            TrayEvent::Other => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, ms: u64) -> Instant {
        base + Duration::from_millis(ms)
    }

    #[test]
    fn a_single_click_toggles() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        assert!(gate.accept_at(TrayEvent::Click, t));
    }

    #[test]
    fn a_double_click_toggles_only_once() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        // First click: down/up -> one toggle.
        assert!(gate.accept_at(TrayEvent::Click, t));
        // Second press inside the double-click time: dblclk then up.
        assert!(!gate.accept_at(TrayEvent::DoubleClick, at(t, 180)));
        assert!(!gate.accept_at(TrayEvent::Click, at(t, 220)));
        // A later, separate click toggles again.
        assert!(gate.accept_at(TrayEvent::Click, at(t, 900)));
    }

    #[test]
    fn duplicate_up_messages_for_one_click_count_once() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        // Legacy WM_LBUTTONUP and NIN_SELECT for the same physical click.
        assert!(gate.accept_at(TrayEvent::Click, t));
        assert!(!gate.accept_at(TrayEvent::Click, at(t, 15)));
    }

    #[test]
    fn separate_clicks_both_toggle() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        assert!(gate.accept_at(TrayEvent::Click, t));
        assert!(gate.accept_at(TrayEvent::Click, at(t, 400)));
        assert!(gate.accept_at(TrayEvent::Click, at(t, 800)));
    }

    #[test]
    fn other_notifications_never_toggle() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        assert!(!gate.accept_at(TrayEvent::Other, t));
        assert!(!gate.accept_at(TrayEvent::Other, at(t, 500)));
    }

    #[test]
    fn a_double_click_does_not_eat_a_later_real_click() {
        let mut gate = ClickGate::new();
        let t = Instant::now();
        assert!(!gate.accept_at(TrayEvent::DoubleClick, t));
        assert!(!gate.accept_at(TrayEvent::Click, at(t, 60)));
        assert!(gate.accept_at(TrayEvent::Click, at(t, 600)));
    }
}
