//! The "Try it" box: keys are fed to *both* layouts side by side while the
//! panel has focus, and nothing is ever injected into another application.
//!
//! The preview keeps its own two engines, separate from the real typing
//! session, so experimenting in the panel can never leak text or change the
//! active layout.

use keyboard_core::{Engine, Key, Profile};

use crate::session::SessionKey;

pub struct Preview {
    sera: Engine,
    power: Engine,
    /// Raw keys typed in the box (what the user physically pressed).
    pub raw: String,
    /// Finished output of each layout.
    pub sera_out: String,
    pub power_out: String,
}

impl Default for Preview {
    fn default() -> Self {
        Self::new()
    }
}

impl Preview {
    pub fn new() -> Self {
        Self {
            sera: Engine::new(Profile::sera_phonetic()),
            power: Engine::new(Profile::power_geez()),
            raw: String::new(),
            sera_out: String::new(),
            power_out: String::new(),
        }
    }

    pub fn clear(&mut self) {
        self.sera = Engine::new(Profile::sera_phonetic());
        self.power = Engine::new(Profile::power_geez());
        self.raw.clear();
        self.sera_out.clear();
        self.power_out.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty() && self.sera_out.is_empty() && self.power_out.is_empty()
    }

    /// Keys still waiting for their vowel, e.g. `s`.
    pub fn sera_pending(&self) -> &str {
        self.sera.pending()
    }

    pub fn power_pending(&self) -> &str {
        self.power.pending()
    }

    /// Feed one physical key to both layouts.
    pub fn feed(&mut self, key: SessionKey) {
        match key {
            SessionKey::Char(c) => {
                self.raw.push(c);
                self.step(Key::Char(c));
            }
            SessionKey::Space => {
                self.raw.push(' ');
                self.step(Key::Space);
                self.sera_out.push(' ');
                self.power_out.push(' ');
            }
            SessionKey::Enter | SessionKey::Tab => {
                self.step(Key::Enter);
            }
            SessionKey::Backspace => {
                self.raw.pop();
                self.step(Key::Backspace);
            }
            SessionKey::Escape => {
                self.step(Key::Escape);
                self.raw.clear();
            }
            SessionKey::Other => {}
        }
    }

    fn step(&mut self, key: Key) {
        let a = self.sera.feed(key);
        self.sera_out.push_str(&a.text);
        let b = self.power.feed(key);
        self.power_out.push_str(&b.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_all(preview: &mut Preview, text: &str) {
        for ch in text.chars() {
            let key = match ch {
                ' ' => SessionKey::Space,
                other => SessionKey::Char(other),
            };
            preview.feed(key);
        }
    }

    #[test]
    fn feeds_both_layouts_the_same_keys() {
        let mut p = Preview::new();
        feed_all(&mut p, "se");
        assert_eq!(p.raw, "se");
        assert_eq!(p.sera_out, "ሰ");
        assert_eq!(p.sera_pending(), "");
        // Power Ge'ez reads the same `s` + `e` as the fourth order.
        assert_eq!(p.power_out, "ስ");
        assert_eq!(p.power_pending(), "");

        let mut p = Preview::new();
        feed_all(&mut p, "slame");
        assert_eq!(p.power_out, "ሰላም");
    }

    #[test]
    fn space_settles_a_lone_consonant_then_adds_a_space() {
        let mut p = Preview::new();
        feed_all(&mut p, "s ");
        assert_eq!(p.sera_out, "ስ ");
        assert_eq!(p.sera_pending(), "");
        assert_eq!(p.raw, "s ");
    }

    #[test]
    fn escape_cancels_pending_and_clear_resets_everything() {
        let mut p = Preview::new();
        feed_all(&mut p, "s");
        assert_eq!(p.sera_pending(), "s");
        p.feed(SessionKey::Escape);
        assert_eq!(p.sera_pending(), "");
        assert_eq!(p.power_pending(), "");
        assert!(p.raw.is_empty());

        feed_all(&mut p, "se");
        assert!(!p.is_empty());
        p.clear();
        assert!(p.is_empty());
        assert_eq!(p.sera_out, "");
        assert_eq!(p.power_out, "");
        assert_eq!(p.raw, "");
    }
}
