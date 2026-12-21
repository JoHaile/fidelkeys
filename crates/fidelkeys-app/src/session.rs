//! Pure typing-session state machine.
//!
//! This is everything the Windows hook needs to decide, minus Windows:
//! which mode is active, what the tray should show, and what text must be
//! injected for each key. The Windows layer only translates a key event into
//! a [`SessionKey`], applies the returned [`Action`], and forwards
//! `pass_through` keys to the application.

use keyboard_core::{Disposition, Engine, Key, Profile};

use crate::hotkey::Hotkey;

/// The two Amharic layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    Sera,
    Power,
}

impl Layout {
    pub fn as_str(self) -> &'static str {
        match self {
            Layout::Sera => "sera",
            Layout::Power => "power",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "sera" | "sera_phonetic" | "phonetic" => Some(Layout::Sera),
            "power" | "power_geez" | "powergeez" => Some(Layout::Power),
            _ => None,
        }
    }

    pub fn profile(self) -> Profile {
        match self {
            Layout::Sera => Profile::sera_phonetic(),
            Layout::Power => Profile::power_geez(),
        }
    }

    /// Name shown in the tray tooltip and menu.
    pub fn display_name(self) -> &'static str {
        match self {
            Layout::Sera => "Phonetic (SERA)",
            Layout::Power => "Power Ge'ez",
        }
    }
}

/// What the app is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    English,
    Sera,
    Power,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::English => "english",
            Mode::Sera => "sera",
            Mode::Power => "power",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "english" | "en" | "off" => Some(Mode::English),
            other => Layout::parse(other).map(Mode::from_layout),
        }
    }

    pub fn from_layout(layout: Layout) -> Self {
        match layout {
            Layout::Sera => Mode::Sera,
            Layout::Power => Mode::Power,
        }
    }

    pub fn layout(self) -> Option<Layout> {
        match self {
            Mode::English => None,
            Mode::Sera => Some(Layout::Sera),
            Mode::Power => Some(Layout::Power),
        }
    }

    /// Name shown in the tray tooltip, e.g. `Phonetic (SERA)`.
    pub fn display_name(self) -> &'static str {
        match self {
            Mode::English => "English",
            Mode::Sera => Layout::Sera.display_name(),
            Mode::Power => Layout::Power.display_name(),
        }
    }
}

/// A key event reduced to what the typing engine cares about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKey {
    /// A printable character with Shift already applied.
    Char(char),
    Space,
    Enter,
    Tab,
    Backspace,
    Escape,
    /// Anything else (navigation keys, function keys, modifiers alone,
    /// non-QWERTY keys, ...): flush pending text, then let the key through.
    Other,
}

/// What the frontend should do after a key or tray action.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Action {
    /// Text to inject into the focused application (possibly empty).
    pub inject: String,
    /// Whether the original key event should reach the application.
    pub pass_through: bool,
    /// True when the active mode changed (refresh tray icon, save settings).
    pub mode_changed: bool,
}

impl Action {
    fn from_feed(text: String, disposition: Disposition) -> Self {
        Self {
            inject: text,
            pass_through: disposition == Disposition::PassThrough,
            mode_changed: false,
        }
    }
}

/// Mode + engine + hotkey: the single source of truth for typing behaviour.
#[derive(Debug, Clone)]
pub struct Session {
    mode: Mode,
    last_amharic: Layout,
    engine: Engine,
    hotkey: Hotkey,
}

impl Session {
    /// Start a session. If `mode` is an Amharic mode it also becomes
    /// `last_amharic`, so the two can never disagree.
    pub fn new(mode: Mode, last_amharic: Layout, hotkey: Hotkey) -> Self {
        let (mode, last_amharic) = match mode.layout() {
            Some(layout) => (mode, layout),
            None => (mode, last_amharic),
        };
        Self {
            mode,
            last_amharic,
            engine: Engine::new(last_amharic.profile()),
            hotkey,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn last_amharic(&self) -> Layout {
        self.last_amharic
    }

    pub fn hotkey(&self) -> Hotkey {
        self.hotkey
    }

    /// Replace the global toggle hotkey.
    pub fn set_hotkey(&mut self, hotkey: Hotkey) {
        self.hotkey = hotkey;
    }

    /// Choose which Amharic layout the toggle returns to. If an Amharic layout
    /// is active right now, FidelKeys switches to the chosen one immediately;
    /// any pending text is flushed in the layout that was active before, and
    /// returned for injection. Returns an empty string when nothing changed.
    pub fn set_last_amharic(&mut self, layout: Layout) -> String {
        if self.mode.layout() == Some(layout) {
            self.last_amharic = layout;
            return String::new();
        }
        if self.mode.layout().is_some() {
            let flushed = self.flush();
            self.last_amharic = layout;
            self.mode = Mode::from_layout(layout);
            self.engine = Engine::new(layout.profile());
            return flushed;
        }
        self.last_amharic = layout;
        String::new()
    }

    /// Keys typed so far that are waiting for the next key.
    pub fn pending(&self) -> &str {
        self.engine.pending()
    }

    /// Commit pending text using the current layout and clear the buffer.
    pub fn flush(&mut self) -> String {
        self.engine.flush()
    }

    /// Switch directly to a mode. Returns any pending text to inject first;
    /// it is resolved with the *old* layout. Switching to the same mode is a
    /// no-op.
    pub fn set_mode(&mut self, mode: Mode) -> String {
        if mode == self.mode {
            return String::new();
        }
        let flushed = self.flush();
        self.mode = mode;
        if let Some(layout) = mode.layout() {
            self.last_amharic = layout;
            self.engine = Engine::new(layout.profile());
        }
        flushed
    }

    /// Switch English <-> last Amharic layout. Returns pending text to inject.
    pub fn toggle(&mut self) -> String {
        match self.mode.layout() {
            Some(_) => self.set_mode(Mode::English),
            None => self.set_mode(Mode::from_layout(self.last_amharic)),
        }
    }

    /// Advance to the next mode in the tray-click cycle:
    /// English -> Phonetic (SERA) -> Power Ge'ez -> English.
    /// Pending text is flushed in the old layout first.
    pub fn cycle(&mut self) -> String {
        let next = match self.mode {
            Mode::English => Mode::Sera,
            Mode::Sera => Mode::Power,
            Mode::Power => Mode::English,
        };
        self.set_mode(next)
    }

    /// Flush pending text and let the key through untouched.
    pub fn passthrough(&mut self) -> Action {
        Action {
            inject: self.flush(),
            pass_through: true,
            mode_changed: false,
        }
    }

    /// Handle one key press according to the active mode.
    pub fn handle(&mut self, key: SessionKey) -> Action {
        if self.mode == Mode::English {
            return Action {
                inject: self.flush(),
                pass_through: true,
                mode_changed: false,
            };
        }
        match key {
            SessionKey::Char(c) => {
                let outcome = self.engine.feed(Key::Char(c));
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Space => {
                let outcome = self.engine.feed(Key::Space);
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Enter => {
                let outcome = self.engine.feed(Key::Enter);
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Tab => {
                let outcome = self.engine.feed(Key::Tab);
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Backspace => {
                let outcome = self.engine.feed(Key::Backspace);
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Escape => {
                let outcome = self.engine.feed(Key::Escape);
                Action::from_feed(outcome.text, outcome.disposition)
            }
            SessionKey::Other => self.passthrough(),
        }
    }

    /// Handle a fresh press of the global toggle hotkey.
    pub fn toggle_hotkey(&mut self) -> Action {
        Action {
            inject: self.toggle(),
            pass_through: false,
            mode_changed: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(mode: Mode) -> Session {
        Session::new(mode, Layout::Sera, Hotkey::default())
    }

    /// Simulate typing: collects injected text and returns it with whether
    /// the final key would have passed through.
    fn type_keys(session: &mut Session, keys: &str) -> String {
        let mut out = String::new();
        for ch in keys.chars() {
            let key = match ch {
                ' ' => SessionKey::Space,
                '\n' => SessionKey::Enter,
                '\t' => SessionKey::Tab,
                other => SessionKey::Char(other),
            };
            let action = session.handle(key);
            out.push_str(&action.inject);
            if action.pass_through && ch == ' ' {
                out.push(' ');
            }
        }
        out
    }

    #[test]
    fn sare_default_types_sera_words() {
        let mut s = session(Mode::Sera);
        // "selam" keeps "m" in the buffer until Space settles it.
        assert_eq!(type_keys(&mut s, "selam"), "ሰላ");
        assert_eq!(s.pending(), "m");
        let space = s.handle(SessionKey::Space);
        assert_eq!(space.inject, "ም");
        assert!(space.pass_through);
        assert_eq!(s.pending(), "");
        // The trailing Space flushes the last syllable of "amarNa".
        assert_eq!(type_keys(&mut s, " amarNa "), " አማርኛ ");
        assert_eq!(s.pending(), "");
    }

    #[test]
    fn starts_silently_buffering_a_bare_consonant() {
        let mut s = session(Mode::Sera);
        let a = s.handle(SessionKey::Char('s'));
        assert_eq!(a.inject, "");
        assert!(!a.pass_through);
        assert_eq!(s.pending(), "s");
        let b = s.handle(SessionKey::Char('e'));
        assert_eq!(b.inject, "ሰ");
        assert!(!b.pass_through);
        assert_eq!(s.pending(), "");
    }

    #[test]
    fn a_lone_uppercase_q_is_committed_only_when_the_buffer_is_flushed() {
        // Reported bug: pressing Q once showed nothing, a second press wrote
        // one letter, and the other one appeared later somewhere else. A bare
        // consonant cannot be shown early (`Qa` is ቃ, not ቅ + አ), so the
        // session keeps it buffered and the Windows layer commits it on idle.
        let mut s = session(Mode::Sera);
        let first = s.handle(SessionKey::Char('Q'));
        assert_eq!(first.inject, "");
        assert!(!first.pass_through);
        assert_eq!(s.pending(), "Q");
        // The idle commit turns the buffered key into ቅ exactly once.
        assert_eq!(s.flush(), "ቅ");
        assert_eq!(s.pending(), "");
        assert_eq!(s.flush(), "");

        // Two presses: the second settles the first, the second is buffered.
        let mut s = session(Mode::Sera);
        assert_eq!(type_keys(&mut s, "QQ"), "ቅ");
        assert_eq!(s.pending(), "Q");
        assert_eq!(s.flush(), "ቅ");

        // A vowel after the consonant is still one syllable, never two letters.
        let mut s = session(Mode::Sera);
        assert_eq!(type_keys(&mut s, "Qa"), "ቃ");
        assert_eq!(s.pending(), "");
        let mut s = session(Mode::Sera);
        assert_eq!(type_keys(&mut s, "qua"), "ቋ");
    }

    #[test]
    fn english_mode_passes_everything_through() {
        let mut s = session(Mode::English);
        for key in ["selam", " ", "\n"] {
            for ch in key.chars() {
                let k = match ch {
                    ' ' => SessionKey::Space,
                    '\n' => SessionKey::Enter,
                    c => SessionKey::Char(c),
                };
                let action = s.handle(k);
                assert_eq!(action.inject, "");
                assert!(action.pass_through);
            }
        }
        assert!(s.handle(SessionKey::Other).pass_through);
    }

    #[test]
    fn toggle_goes_between_english_and_last_amharic_layout() {
        let mut s = session(Mode::English);
        // Fresh English session: toggling on goes to the last Amharic layout (SERA).
        let a = s.toggle_hotkey();
        assert_eq!(s.mode(), Mode::Sera);
        assert!(a.mode_changed && a.inject.is_empty());

        let a = s.toggle_hotkey();
        assert_eq!(s.mode(), Mode::English);
        assert!(a.mode_changed);

        // Choosing Power Ge'ez directly makes it the "last Amharic" layout.
        s.set_mode(Mode::Power);
        s.toggle();
        assert_eq!(s.mode(), Mode::English);
        s.toggle();
        assert_eq!(s.mode(), Mode::Power);
        assert_eq!(s.last_amharic(), Layout::Power);
    }

    #[test]
    fn tray_cycle_visits_all_three_modes_and_flushes_pending_text() {
        let mut s = session(Mode::English);
        assert_eq!(s.cycle(), "");
        assert_eq!(s.mode(), Mode::Sera);
        // Pending text is resolved in SERA before moving on to Power Ge'ez.
        assert_eq!(type_keys(&mut s, "k"), "");
        assert_eq!(s.cycle(), "ክ");
        assert_eq!(s.mode(), Mode::Power);
        assert_eq!(s.last_amharic(), Layout::Power);
        assert_eq!(s.cycle(), "");
        assert_eq!(s.mode(), Mode::English);
        // And round again from the top.
        assert_eq!(s.cycle(), "");
        assert_eq!(s.mode(), Mode::Sera);

        // The hotkey keeps its English <-> last Amharic job: after visiting
        // Power Ge'ez, leaving it for English and pressing the hotkey returns
        // to Power Ge'ez, not to SERA.
        let mut s = session(Mode::Power);
        assert_eq!(s.cycle(), "");
        assert_eq!(s.mode(), Mode::English);
        assert_eq!(s.last_amharic(), Layout::Power);
        let a = s.toggle_hotkey();
        assert_eq!(a.inject, "");
        assert_eq!(s.mode(), Mode::Power);
    }

    #[test]
    fn switching_mode_flushes_pending_text_in_the_old_layout() {
        let mut s = session(Mode::Sera);
        assert_eq!(type_keys(&mut s, "k"), "");
        assert_eq!(s.pending(), "k");
        // Leaving SERA commits the pending "k" as SERA's ክ, not Power's ከ.
        let switched = s.set_mode(Mode::Power);
        assert_eq!(switched, "ክ");
        assert_eq!(s.pending(), "");
        // Now typing in Power Ge'ez uses that layout.
        assert_eq!(type_keys(&mut s, "kWa "), "ኳ ");
    }

    #[test]
    fn toggle_flushes_pending_text_too() {
        let mut s = session(Mode::Sera);
        type_keys(&mut s, "s");
        let action = s.toggle_hotkey();
        assert_eq!(action.inject, "ስ");
        assert!(action.mode_changed);
        assert_eq!(s.mode(), Mode::English);
        assert_eq!(s.pending(), "");
        // English now passes through; nothing leaks.
        let a = s.handle(SessionKey::Char('e'));
        assert!(a.pass_through);
        assert_eq!(a.inject, "");
    }

    #[test]
    fn other_keys_and_shortcuts_flush_then_pass_through() {
        let mut s = session(Mode::Power);
        type_keys(&mut s, "s");
        assert_eq!(s.pending(), "s");
        let action = s.handle(SessionKey::Other);
        assert_eq!(action.inject, "ሰ");
        assert!(action.pass_through);
        assert_eq!(s.pending(), "");

        type_keys(&mut s, "l");
        let action = s.passthrough(); // Ctrl / Alt / Win combos
        assert_eq!(action.inject, "ለ");
        assert!(action.pass_through);
    }

    #[test]
    fn backspace_edits_pending_keys_then_passes_through() {
        let mut s = session(Mode::Sera);
        type_keys(&mut s, "si");
        assert_eq!(s.pending(), "si");
        let a = s.handle(SessionKey::Backspace);
        assert_eq!(a.inject, "");
        assert!(!a.pass_through);
        assert_eq!(s.pending(), "s");
        let b = s.handle(SessionKey::Backspace);
        assert!(!b.pass_through);
        assert_eq!(s.pending(), "");
        let c = s.handle(SessionKey::Backspace);
        assert!(c.pass_through);
        assert_eq!(c.inject, "");
    }

    #[test]
    fn escape_cancels_pending_only_when_there_is_something_to_cancel() {
        let mut s = session(Mode::Sera);
        type_keys(&mut s, "s");
        let a = s.handle(SessionKey::Escape);
        assert_eq!(a.inject, "");
        assert!(!a.pass_through);
        assert_eq!(s.pending(), "");
        let b = s.handle(SessionKey::Escape);
        assert!(b.pass_through);
    }

    #[test]
    fn enter_and_tab_flush_pending_then_pass_through() {
        let mut s = session(Mode::Sera);
        type_keys(&mut s, "selam");
        let a = s.handle(SessionKey::Enter);
        assert_eq!(a.inject, "ም");
        assert!(a.pass_through);
        type_keys(&mut s, "bet");
        let b = s.handle(SessionKey::Tab);
        assert_eq!(b.inject, "ት");
        assert!(b.pass_through);
    }

    #[test]
    fn set_last_amharic_switches_an_active_amharic_mode_and_flushes_first() {
        // From English: only the remembered layout changes.
        let mut s = session(Mode::English);
        assert_eq!(s.set_last_amharic(Layout::Power), "");
        assert_eq!(s.mode(), Mode::English);
        assert_eq!(s.last_amharic(), Layout::Power);

        // From SERA with pending text: flushes as SERA, then switches to Power.
        let mut s = session(Mode::Sera);
        type_keys(&mut s, "s");
        assert_eq!(s.pending(), "s");
        assert_eq!(s.set_last_amharic(Layout::Power), "ስ");
        assert_eq!(s.mode(), Mode::Power);
        assert_eq!(s.last_amharic(), Layout::Power);
        assert_eq!(s.pending(), "");
        // Same layout again is a no-op.
        assert_eq!(s.set_last_amharic(Layout::Power), "");
        assert_eq!(s.mode(), Mode::Power);
    }

    #[test]
    fn set_hotkey_replaces_the_shortcut() {
        let mut s = session(Mode::Sera);
        let hk = Hotkey::parse("ctrl+alt+a").unwrap();
        s.set_hotkey(hk);
        assert_eq!(s.hotkey(), hk);
    }

    #[test]
    fn power_geez_mode_uses_its_own_layout() {
        let mut s = session(Mode::Power);
        assert_eq!(type_keys(&mut s, "slame"), "ሰላም");
        assert_eq!(s.mode(), Mode::Power);
        // x -> አ, m commits as መ when 's' arrives, then s waits for a vowel.
        assert_eq!(type_keys(&mut s, " xms"), " አመ");
        let space = s.handle(SessionKey::Space);
        assert_eq!(space.inject, "ሰ");
        assert!(space.pass_through);
        // h[ -> ኀ, etc. still work mid-session.
        assert_eq!(type_keys(&mut s, "h["), "ኀ");
    }

    #[test]
    fn digits_and_symbols_pass_through_literally_in_sera() {
        let mut s = session(Mode::Sera);
        assert_eq!(type_keys(&mut s, "12!"), "12!");
        assert_eq!(s.pending(), "");
    }
}
