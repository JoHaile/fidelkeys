//! Hotkey recorder state machine (pure, no Windows types).
//!
//! While recording, the keyboard hook passes every key straight through to
//! the control panel, which feeds the key here. The first non-modifier key
//! decides: a valid combination is accepted, anything else is rejected with a
//! short reason the panel shows under the recorder.

use crate::hotkey::Hotkey;
use crate::policy::{is_modifier_key, Modifiers};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordState {
    /// Not recording; the panel shows the active hotkey.
    Idle,
    /// Waiting for the user to press a combination.
    Recording,
    /// The last press was not usable; still recording.
    Rejected(String),
    /// A valid combination was captured.
    Accepted(Hotkey),
}

pub struct Recorder {
    pub state: RecordState,
    /// Modifiers currently held down (shown live as keycaps).
    pub held: Modifiers,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            state: RecordState::Idle,
            held: Modifiers::NONE,
        }
    }

    pub fn is_recording(&self) -> bool {
        matches!(self.state, RecordState::Recording | RecordState::Rejected(_))
    }

    pub fn begin(&mut self) {
        self.state = RecordState::Recording;
        self.held = Modifiers::NONE;
    }

    pub fn cancel(&mut self) {
        self.state = RecordState::Idle;
        self.held = Modifiers::NONE;
    }

    /// A modifier key went down: show it as held, do not decide yet.
    pub fn note_modifier(&mut self, mods: Modifiers) {
        if self.is_recording() {
            self.held = mods;
        }
    }

    /// Feed a physical key. Returns `Some` when a valid hotkey was captured.
    pub fn feed(&mut self, vk: u32, mods: Modifiers) -> Option<Hotkey> {
        if !self.is_recording() {
            return None;
        }
        if is_modifier_key(vk) {
            self.held = mods;
            return None;
        }
        self.held = mods;
        match Hotkey::from_parts(mods.ctrl, mods.alt, mods.shift, mods.win, vk as u16) {
            Some(hotkey) => {
                self.state = RecordState::Accepted(hotkey);
                Some(hotkey)
            }
            None => {
                self.state = RecordState::Rejected(if !(mods.ctrl || mods.alt || mods.win) {
                    "Add Ctrl, Alt or Win — Shift alone would swallow normal typing.".to_string()
                } else {
                    "That key cannot be part of the shortcut.".to_string()
                });
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VK_A: u32 = 0x41;
    const VK_SPACE: u32 = 0x20;
    const VK_F5: u32 = 0x74;
    const VK_RETURN: u32 = 0x0D;

    #[test]
    fn ignores_keys_until_recording_starts() {
        let mut r = Recorder::new();
        assert!(r.feed(VK_A, Modifiers::CTRL).is_none());
        assert_eq!(r.state, RecordState::Idle);
    }

    #[test]
    fn modifier_only_presses_are_held_not_decided() {
        let mut r = Recorder::new();
        r.begin();
        assert!(r.feed(0x11, Modifiers::CTRL).is_none()); // VK_CONTROL
        assert!(r.is_recording());
        assert!(r.held.ctrl);
    }

    #[test]
    fn accepts_a_valid_combination() {
        let mut r = Recorder::new();
        r.begin();
        let hk = r.feed(VK_SPACE, Modifiers::CTRL_SHIFT).unwrap();
        assert_eq!(hk.label(), "Ctrl+Shift+Space");
        assert_eq!(r.state, RecordState::Accepted(hk));
        assert!(!r.is_recording());
    }

    #[test]
    fn rejects_shift_or_bare_keys_but_keeps_recording() {
        let mut r = Recorder::new();
        r.begin();
        assert!(r.feed(VK_A, Modifiers::SHIFT).is_none());
        assert!(matches!(r.state, RecordState::Rejected(_)));
        assert!(r.is_recording());
        // A key outside the allowed table is rejected too.
        assert!(r.feed(VK_RETURN, Modifiers::CTRL).is_none());
        assert!(r.is_recording());
        // And the next good press still works.
        assert!(r.feed(VK_F5, Modifiers::CTRL_ALT).is_some());
    }

    #[test]
    fn cancel_returns_to_idle() {
        let mut r = Recorder::new();
        r.begin();
        r.cancel();
        assert_eq!(r.state, RecordState::Idle);
        assert!(r.feed(VK_A, Modifiers::CTRL).is_none());
    }
}
