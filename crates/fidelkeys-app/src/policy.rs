//! Pure key-event policy for the keyboard hook.
//!
//! Everything the hook decides about a key press, with Windows reduced to a
//! virtual-key code and a snapshot of the held modifiers. `win/hook.rs` is
//! only the thin Win32 shell around this module, which keeps all of the
//! tricky rules unit-testable on any machine.
//!
//! Rules for a fresh key-down, in order:
//! 1. Modifier keys alone pass through without flushing pending text, so
//!    shifted/modified letters (`s` then Shift+`a` → ሳ, `s` then Ctrl+`c`)
//!    resolve pending text at the letter key itself.
//! 2. The toggle hotkey (default Ctrl+Shift+Space) flushes pending text,
//!    switches English <-> last Amharic layout, is swallowed, and does not
//!    repeat while held.
//! 3. Ctrl, Alt (including AltGr) or Win held: flush pending text, pass on.
//! 4. Space, Enter, Tab, Backspace, Escape and printable US-QWERTY keys go to
//!    the session; it decides whether to swallow or pass through.
//! 5. Anything else (arrows, F-keys, numpad, ...): flush pending, pass on.
//!
//! Every swallowed key-down also swallows its matching key-up, so the
//! focused application never sees a key released that it never saw pressed.

use crate::keymap::char_for_vk;
use crate::session::{Session, SessionKey};

// Virtual-key codes for keys the policy treats specially.
const VK_BACK: u32 = 0x08;
const VK_TAB: u32 = 0x09;
const VK_RETURN: u32 = 0x0D;
const VK_SHIFT: u32 = 0x10;
const VK_CONTROL: u32 = 0x11;
const VK_MENU: u32 = 0x12;
const VK_ESCAPE: u32 = 0x1B;
const VK_SPACE: u32 = 0x20;
const VK_LWIN: u32 = 0x5B;
const VK_RWIN: u32 = 0x5C;
const VK_LSHIFT: u32 = 0xA0;
const VK_RSHIFT: u32 = 0xA1;
const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LMENU: u32 = 0xA4;
const VK_RMENU: u32 = 0xA5;

/// Which modifier keys were held when a key was pressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    pub const NONE: Modifiers = Modifiers {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
    };

    pub const SHIFT: Modifiers = Modifiers {
        ctrl: false,
        alt: false,
        shift: true,
        win: false,
    };

    pub const CTRL: Modifiers = Modifiers {
        ctrl: true,
        alt: false,
        shift: false,
        win: false,
    };

    pub const CTRL_ALT: Modifiers = Modifiers {
        ctrl: true,
        alt: true,
        shift: false,
        win: false,
    };

    pub const CTRL_SHIFT: Modifiers = Modifiers {
        ctrl: true,
        alt: false,
        shift: true,
        win: false,
    };

    pub const ALT: Modifiers = Modifiers {
        ctrl: false,
        alt: true,
        shift: false,
        win: false,
    };

    pub const WIN: Modifiers = Modifiers {
        ctrl: false,
        alt: false,
        shift: false,
        win: true,
    };
}

/// What the hook should do about one key event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Decision {
    /// True: return `LRESULT(1)` so the key never reaches the application.
    pub swallow: bool,
    /// Text to inject into the focused application before the key is
    /// swallowed or passed on (usually flushed pending text, possibly empty).
    pub inject: String,
    /// The toggle hotkey changed the active mode (refresh tray, save settings).
    pub mode_changed: bool,
}

impl Decision {
    fn pass(inject: String) -> Self {
        Self {
            swallow: false,
            inject,
            mode_changed: false,
        }
    }

    fn swallow(inject: String) -> Self {
        Self {
            swallow: true,
            inject,
            mode_changed: false,
        }
    }
}

/// Is this virtual-key code a modifier key on its own?
pub fn is_modifier_key(vk: u32) -> bool {
    matches!(
        vk,
        VK_SHIFT
            | VK_CONTROL
            | VK_MENU
            | VK_LWIN
            | VK_RWIN
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_LMENU
            | VK_RMENU
    )
}

/// Reduce a virtual-key code plus Shift state to what the engine cares about.
pub fn session_key_for(vk: u32, shift: bool) -> SessionKey {
    match vk {
        VK_SPACE => SessionKey::Space,
        VK_RETURN => SessionKey::Enter,
        VK_TAB => SessionKey::Tab,
        VK_BACK => SessionKey::Backspace,
        VK_ESCAPE => SessionKey::Escape,
        _ => match char_for_vk(vk, shift) {
            Some(c) => SessionKey::Char(c),
            None => SessionKey::Other,
        },
    }
}

/// Remembers which keys are currently swallowed (for key-up pairing) and
/// whether the hotkey key is being held down.
#[derive(Debug, Clone)]
pub struct KeyTracker {
    hotkey_key_down: bool,
    /// Indexed by virtual-key code: was this key's key-down swallowed?
    swallowed_up: [bool; 256],
}

impl Default for KeyTracker {
    fn default() -> Self {
        Self {
            hotkey_key_down: false,
            swallowed_up: [false; 256],
        }
    }
}

fn key_index(vk: u32) -> usize {
    (vk as usize) & 0xFF
}

impl KeyTracker {
    /// Decide what to do about a key-down (including auto-repeats).
    pub fn on_key_down(&mut self, session: &mut Session, vk: u32, mods: Modifiers) -> Decision {
        // 1. Modifier keys alone pass through and leave pending text alone.
        if is_modifier_key(vk) {
            return Decision::pass(String::new());
        }

        let idx = key_index(vk);
        let hotkey = session.hotkey();

        // 2. Toggle hotkey?
        if hotkey.vk as u32 == vk {
            if hotkey.matches(mods.ctrl, mods.alt, mods.shift, mods.win, vk as u16) {
                // Auto-repeat of the held hotkey: keep swallowing the repeats
                // without toggling again.
                if self.hotkey_key_down {
                    return Decision::swallow(String::new());
                }
                self.hotkey_key_down = true;
                self.swallowed_up[idx] = true;
                let action = session.toggle_hotkey();
                return Decision {
                    swallow: true,
                    inject: action.inject,
                    mode_changed: true,
                };
            }
            // Hotkey key still held after its modifiers changed: keep
            // swallowing it so it does not leak as a stray character.
            if self.hotkey_key_down {
                return Decision::swallow(String::new());
            }
        }

        // 3. Ctrl / Alt / Win combinations (AltGr arrives as Ctrl+Alt).
        if mods.ctrl || mods.alt || mods.win {
            self.swallowed_up[idx] = false;
            let action = session.passthrough();
            return Decision::pass(action.inject);
        }

        // 4. Ordinary typing.
        let key = session_key_for(vk, mods.shift);
        let action = session.handle(key);
        self.swallowed_up[idx] = !action.pass_through;
        Decision {
            swallow: !action.pass_through,
            inject: action.inject,
            mode_changed: action.mode_changed,
        }
    }

    /// Record that a key-down was swallowed by someone else (the control
    /// panel's preview box), so its matching key-up is swallowed too.
    pub fn mark_swallowed(&mut self, vk: u32, swallowed: bool) {
        self.swallowed_up[key_index(vk)] = swallowed;
    }

    /// Decide what to do about a key-up. Returns true to swallow it.
    pub fn on_key_up(&mut self, session: &Session, vk: u32) -> bool {
        let idx = key_index(vk);
        if session.hotkey().vk as u32 == vk {
            self.hotkey_key_down = false;
        }
        if self.swallowed_up[idx] {
            self.swallowed_up[idx] = false;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hotkey::Hotkey;
    use crate::session::{Layout, Mode};

    fn session(mode: Mode) -> Session {
        Session::new(mode, Layout::Sera, Hotkey::default())
    }

    // Virtual-key codes used by the tests (US QWERTY).
    const VK_A: u32 = 0x41;
    const VK_C: u32 = 0x43;
    const VK_E: u32 = 0x45;
    const VK_K: u32 = 0x4B;
    const VK_L: u32 = 0x4C;
    const VK_M: u32 = 0x4D;
    const VK_Q: u32 = 0x51;
    const VK_S: u32 = 0x53;
    const VK_LEFT: u32 = 0x25;
    const VK_CAPITAL: u32 = 0x14;
    const VK_SPACE: u32 = 0x20;

    /// Type a lowercase word, one key per character.
    fn type_word(tracker: &mut KeyTracker, session: &mut Session, word: &str) -> String {
        let mut out = String::new();
        for ch in word.chars() {
            let vk = match ch {
                'a'..='z' => 0x41 + (ch as u32 - 'a' as u32),
                other => panic!("test helper only types a-z, got {other:?}"),
            };
            out.push_str(&tracker.on_key_down(session, vk, Modifiers::NONE).inject);
        }
        out
    }

    fn tap(tracker: &mut KeyTracker, session: &mut Session, vk: u32, mods: Modifiers) -> Decision {
        let decision = tracker.on_key_down(session, vk, mods);
        let _ = tracker.on_key_up(session, vk);
        decision
    }

    #[test]
    fn modifier_keys_alone_pass_without_flushing_pending_text() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        // 's' waits in the buffer.
        let d = t.on_key_down(&mut s, VK_S, Modifiers::NONE);
        assert!(d.swallow);
        assert_eq!(d.inject, "");
        assert_eq!(s.pending(), "s");

        // Pressing Shift alone passes and keeps the 's' buffered...
        let d = t.on_key_down(&mut s, VK_SHIFT, Modifiers::SHIFT);
        assert!(!d.swallow);
        assert_eq!(d.inject, "");
        assert_eq!(s.pending(), "s");
        // ...so Shift+A completes the sA rule in one go.
        let d = t.on_key_down(&mut s, VK_A, Modifiers::SHIFT);
        assert!(d.swallow);
        assert_eq!(d.inject, "ሳ");
        assert_eq!(s.pending(), "");
    }

    #[test]
    fn shifted_letters_follow_shift_and_caps_lock_is_ignored() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        // Shift+S, Shift+A -> "SA" -> ጻ (Shift picks a different consonant
        // than lowercase 's').
        let d = t.on_key_down(&mut s, VK_S, Modifiers::SHIFT);
        assert!(d.swallow);
        assert_eq!(d.inject, "");
        assert_eq!(s.pending(), "S");
        let d = t.on_key_down(&mut s, VK_A, Modifiers::SHIFT);
        assert!(d.swallow);
        assert_eq!(d.inject, "ጻ");
        let _ = t.on_key_up(&s, VK_S);
        let _ = t.on_key_up(&s, VK_A);

        // Caps Lock is not a translated key: it flushes pending text and
        // passes through (and nothing in the policy consults its toggle state).
        let d = t.on_key_down(&mut s, VK_S, Modifiers::NONE);
        assert!(d.swallow);
        let d = tap(&mut t, &mut s, VK_CAPITAL, Modifiers::NONE);
        assert!(!d.swallow);
        assert_eq!(d.inject, "ስ");
        // Lowercase keys still behave as lowercase afterwards.
        let d = t.on_key_down(&mut s, VK_A, Modifiers::NONE);
        assert_eq!(d.inject, "አ");
    }

    #[test]
    fn a_lone_shifted_q_is_buffered_for_the_idle_commit() {
        // The reported Q bug, at the policy level: one press must not inject
        // anything (it could still become a syllable), and the buffer must be
        // exactly what the Windows layer commits when the user pauses.
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        let d = t.on_key_down(&mut s, VK_Q, Modifiers::SHIFT);
        assert!(d.swallow);
        assert_eq!(d.inject, "");
        assert_eq!(s.pending(), "Q");
        assert!(t.on_key_up(&s, VK_Q));
        assert_eq!(s.flush(), "ቅ");
    }

    #[test]
    fn space_flushes_pending_text_and_passes_through() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        assert_eq!(type_word(&mut t, &mut s, "selam"), "ሰላ");
        assert_eq!(s.pending(), "m");
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::NONE);
        assert!(!d.swallow, "Space must reach the application");
        assert_eq!(d.inject, "ም");
        assert_eq!(s.pending(), "");
        // Its key-up was not swallowed either: the application saw both.
        assert!(!t.on_key_up(&s, VK_SPACE));
    }

    #[test]
    fn plain_space_is_typed_normally_even_though_it_is_also_the_hotkey_key() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::NONE);
        assert!(!d.swallow);
        assert!(!d.mode_changed);
        assert_eq!(s.mode(), Mode::Sera);
    }

    #[test]
    fn hotkey_flushes_switches_modes_and_suppresses_auto_repeat() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        // "k" is waiting for its vowel.
        let d = t.on_key_down(&mut s, VK_K, Modifiers::NONE);
        assert!(d.swallow);
        assert_eq!(s.pending(), "k");

        // Ctrl+Shift+Space (the default hotkey) flushes 'k' in the SERA
        // layout and switches to English, swallowing the key.
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::CTRL_SHIFT);
        assert!(d.swallow);
        assert!(d.mode_changed);
        assert_eq!(d.inject, "ክ");
        assert_eq!(s.mode(), Mode::English);
        assert_eq!(s.pending(), "");

        // Auto-repeat while the key is still held: swallowed, no toggle.
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::CTRL_SHIFT);
        assert!(d.swallow);
        assert!(!d.mode_changed);
        assert_eq!(d.inject, "");
        assert_eq!(s.mode(), Mode::English);

        // Key-up is swallowed and clears the "held" state.
        assert!(t.on_key_up(&s, VK_SPACE));
        assert!(!t.on_key_up(&s, VK_SPACE));

        // Next fresh press toggles back to the last Amharic layout (SERA).
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::CTRL_SHIFT);
        assert!(d.swallow);
        assert!(d.mode_changed);
        assert_eq!(s.mode(), Mode::Sera);
        assert!(t.on_key_up(&s, VK_SPACE));
    }

    #[test]
    fn holding_the_hotkey_key_without_its_modifiers_still_swallows_repeats() {
        let mut s = session(Mode::English);
        let mut t = KeyTracker::default();
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::CTRL_SHIFT);
        assert!(d.swallow && d.mode_changed);
        // Modifiers released while Space is still held: repeats must vanish,
        // not leak as spaces or toggle anything.
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::NONE);
        assert!(d.swallow);
        assert!(!d.mode_changed);
        assert_eq!(d.inject, "");
        assert!(t.on_key_up(&s, VK_SPACE));
        // After release, Space works normally again (typing in SERA now).
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::NONE);
        assert!(!d.swallow);
        // Space passed through, so its key-up passes through too.
        assert!(!t.on_key_up(&s, VK_SPACE));
    }

    #[test]
    fn hotkey_needs_the_exact_modifier_set() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        // Ctrl+Space is not the hotkey (Ctrl+Shift+Space is).
        let d = t.on_key_down(&mut s, VK_SPACE, Modifiers::CTRL);
        assert!(!d.swallow, "Ctrl+Space is an application shortcut");
        assert!(!d.mode_changed);
        assert_eq!(s.mode(), Mode::Sera);
        let _ = t.on_key_up(&s, VK_SPACE);
    }

    #[test]
    fn ctrl_alt_and_win_combinations_flush_and_pass_through() {
        for mods in [
            Modifiers::CTRL,
            Modifiers::ALT,
            Modifiers::WIN,
            Modifiers::CTRL_ALT, // AltGr
        ] {
            let mut s = session(Mode::Sera);
            let mut t = KeyTracker::default();
            assert_eq!(type_word(&mut t, &mut s, "s"), "");
            assert_eq!(s.pending(), "s");

            // Ctrl/Alt/Win + C: 's' is flushed as ስ, the C key passes through.
            let d = tap(&mut t, &mut s, VK_C, mods);
            assert!(!d.swallow);
            assert_eq!(d.inject, "ስ");
            assert_eq!(s.pending(), "");
            assert_eq!(s.mode(), Mode::Sera);

            // The following C key-up was never swallowed.
            assert!(!t.on_key_up(&s, VK_C));
        }
    }

    #[test]
    fn english_mode_passes_everything_with_empty_injections() {
        let mut s = session(Mode::English);
        let mut t = KeyTracker::default();
        for (vk, mods) in [
            (VK_S, Modifiers::NONE),
            (VK_A, Modifiers::SHIFT),
            (VK_SPACE, Modifiers::NONE),
            (VK_LEFT, Modifiers::NONE),
            (VK_CAPITAL, Modifiers::NONE),
            (VK_C, Modifiers::CTRL),
            (VK_K, Modifiers::ALT),
        ] {
            let d = tap(&mut t, &mut s, vk, mods);
            assert!(!d.swallow, "vk {vk:#x} should pass through in English");
            assert_eq!(d.inject, "");
        }
        assert_eq!(s.mode(), Mode::English);
    }

    #[test]
    fn other_keys_flush_pending_and_pass_through() {
        let mut s = session(Mode::Power);
        let mut t = KeyTracker::default();
        // Power Ge'ez: 's' alone is ስ/ሰ pending; Left arrow flushes it.
        let d = t.on_key_down(&mut s, VK_S, Modifiers::NONE);
        assert!(d.swallow);
        let d = tap(&mut t, &mut s, VK_LEFT, Modifiers::NONE);
        assert!(!d.swallow);
        assert_eq!(d.inject, "ሰ");
        assert_eq!(s.pending(), "");
    }

    #[test]
    fn backspace_edits_pending_keys_then_passes_through() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        // "s" and "i" are both still in the buffer. Note that starting
        // with "si" then "i" would keep growing, so keep it short.
        let _ = t.on_key_down(&mut s, VK_S, Modifiers::NONE);
        let _ = t.on_key_down(&mut s, 0x49, Modifiers::NONE); // 'i'
        assert_eq!(s.pending(), "si");

        let d = tap(&mut t, &mut s, VK_BACK, Modifiers::NONE);
        assert!(d.swallow);
        assert_eq!(s.pending(), "s");
        let d = tap(&mut t, &mut s, VK_BACK, Modifiers::NONE);
        assert!(d.swallow);
        assert_eq!(s.pending(), "");
        // Empty buffer: Backspace reaches the document again.
        let d = tap(&mut t, &mut s, VK_BACK, Modifiers::NONE);
        assert!(!d.swallow);
        assert_eq!(d.inject, "");
    }

    #[test]
    fn escape_cancels_pending_text_only() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        let _ = t.on_key_down(&mut s, VK_S, Modifiers::NONE);
        let d = tap(&mut t, &mut s, VK_ESCAPE, Modifiers::NONE);
        assert!(d.swallow);
        assert_eq!(d.inject, "");
        assert_eq!(s.pending(), "");

        let d = tap(&mut t, &mut s, VK_ESCAPE, Modifiers::NONE);
        assert!(!d.swallow);
    }

    #[test]
    fn enter_and_tab_flush_pending_text_and_pass_through() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        let _ = type_word(&mut t, &mut s, "bet");
        let d = t.on_key_down(&mut s, VK_RETURN, Modifiers::NONE);
        assert!(!d.swallow);
        assert_eq!(d.inject, "ት");
        let _ = t.on_key_up(&s, VK_RETURN);

        let _ = type_word(&mut t, &mut s, "selam");
        let d = t.on_key_down(&mut s, VK_TAB, Modifiers::NONE);
        assert!(!d.swallow);
        assert_eq!(d.inject, "ም");
        let _ = t.on_key_up(&s, VK_TAB);
    }

    #[test]
    fn externally_swallowed_keys_pair_their_key_up_once() {
        let s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        t.mark_swallowed(VK_A, true);
        assert!(t.on_key_up(&s, VK_A));
        assert!(!t.on_key_up(&s, VK_A));
        t.mark_swallowed(VK_A, false);
        assert!(!t.on_key_up(&s, VK_A));
    }

    #[test]
    fn every_swallowed_key_down_swallows_exactly_one_key_up() {
        let mut s = session(Mode::Sera);
        let mut t = KeyTracker::default();
        for vk in [VK_S, VK_E, VK_L, VK_A, VK_M] {
            let d = t.on_key_down(&mut s, vk, Modifiers::NONE);
            assert!(d.swallow);
        }
        for vk in [VK_S, VK_E, VK_L, VK_A, VK_M] {
            assert!(t.on_key_up(&s, vk), "swallowed key {vk:#x} must swallow its key-up");
            assert!(!t.on_key_up(&s, vk), "second key-up for {vk:#x} passes");
        }
        // Keys that passed on key-down pass on key-up too.
        assert!(!t.on_key_up(&s, VK_SHIFT));
        assert!(!t.on_key_up(&s, VK_LEFT));
    }
}
