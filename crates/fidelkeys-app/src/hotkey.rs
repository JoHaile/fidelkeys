//! Global toggle hotkey: parsing, validation, and display.
//!
//! Pure Rust (no Windows types): a hotkey is a set of modifier flags plus a
//! Windows virtual-key code. The table below is the whole set of allowed keys.

/// A global hotkey such as Ctrl+Shift+Space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Windows virtual-key code (for example `0x41` for `A`).
    pub vk: u16,
}

/// Allowed key names and their virtual-key codes (US QWERTY).
const KEYS: &[(&str, u16)] = &[
    ("a", 0x41), ("b", 0x42), ("c", 0x43), ("d", 0x44), ("e", 0x45),
    ("f", 0x46), ("g", 0x47), ("h", 0x48), ("i", 0x49), ("j", 0x4A),
    ("k", 0x4B), ("l", 0x4C), ("m", 0x4D), ("n", 0x4E), ("o", 0x4F),
    ("p", 0x50), ("q", 0x51), ("r", 0x52), ("s", 0x53), ("t", 0x54),
    ("u", 0x55), ("v", 0x56), ("w", 0x57), ("x", 0x58), ("y", 0x59),
    ("z", 0x5A),
    ("0", 0x30), ("1", 0x31), ("2", 0x32), ("3", 0x33), ("4", 0x34),
    ("5", 0x35), ("6", 0x36), ("7", 0x37), ("8", 0x38), ("9", 0x39),
    ("f1", 0x70), ("f2", 0x71), ("f3", 0x72), ("f4", 0x73), ("f5", 0x74),
    ("f6", 0x75), ("f7", 0x76), ("f8", 0x77), ("f9", 0x78), ("f10", 0x79),
    ("f11", 0x7A), ("f12", 0x7B),
    ("space", 0x20),
    ("`", 0xC0), ("-", 0xBD), ("=", 0xBB), (",", 0xBC), (".", 0xBE),
    ("/", 0xBF), (";", 0xBA), ("'", 0xDE), ("[", 0xDB), ("\\", 0xDC),
    ("]", 0xDD),
];

/// The default hotkey: Ctrl+Shift+Space.
///
/// Deliberately avoids Alt: a hook that swallows an Alt+letter combination
/// leaves the foreground app seeing Alt pressed and released on its own,
/// which activates the menu bar in many programs.
pub const DEFAULT: &str = "ctrl+shift+space";

impl Default for Hotkey {
    fn default() -> Self {
        Hotkey::parse(DEFAULT).expect("default hotkey is valid")
    }
}

impl Hotkey {
    /// Parse text like `ctrl+shift+space` or `Ctrl + Alt + A`.
    ///
    /// Rules: at least one of Ctrl, Alt or Win must be present (Shift alone or
    /// a bare key would swallow an ordinary typing key), and the last token
    /// must be one of the keys in the table above.
    pub fn parse(text: &str) -> Result<Self, String> {
        let tokens: Vec<&str> = text.split('+').map(str::trim).collect();
        if tokens.is_empty() || tokens.iter().all(|t| t.is_empty()) {
            return Err("empty hotkey".to_string());
        }
        if tokens.iter().any(|t| t.is_empty()) {
            return Err(format!("missing part around '+' in {text:?}"));
        }
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut win = false;
        let mut key: Option<u16> = None;

        for (index, raw) in tokens.iter().enumerate() {
            let token = raw.to_ascii_lowercase();
            let is_last = index + 1 == tokens.len();
            match token.as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                "win" | "super" | "meta" => win = true,
                _ if is_last => {
                    if let Some((_, vk)) = KEYS.iter().find(|(name, _)| *name == token) {
                        key = Some(*vk);
                    } else {
                        return Err(format!("unknown key {raw:?}"));
                    }
                }
                _ => return Err(format!("unknown modifier {raw:?}")),
            }
        }

        let Some(vk) = key else {
            return Err(format!("hotkey {text:?} has no key"));
        };
        if !(ctrl || alt || win) {
            return Err(format!(
                "hotkey {text:?} needs at least one of ctrl, alt or win"
            ));
        }
        Ok(Self { ctrl, alt, shift, win, vk })
    }

    /// Build a hotkey from the parts the control panel records. Returns `None`
    /// when the combination would be invalid (no Ctrl/Alt/Win, or a key that
    /// is not in the allowed table).
    pub fn from_parts(ctrl: bool, alt: bool, shift: bool, win: bool, vk: u16) -> Option<Self> {
        if !(ctrl || alt || win) {
            return None;
        }
        if !KEYS.iter().any(|(_, code)| *code == vk) {
            return None;
        }
        Some(Self {
            ctrl,
            alt,
            shift,
            win,
            vk,
        })
    }

    /// The key part on its own, e.g. `Space` or `F4`.
    pub fn key_label(&self) -> String {
        KEYS.iter()
            .find(|(_, vk)| *vk == self.vk)
            .map(|(name, _)| match *name {
                "space" => "Space".to_string(),
                "f1" | "f2" | "f3" | "f4" | "f5" | "f6" | "f7" | "f8" | "f9" | "f10"
                | "f11" | "f12" => name.to_ascii_uppercase(),
                other if other.len() == 1 && other.as_bytes()[0].is_ascii_alphabetic() => {
                    other.to_ascii_uppercase()
                }
                other => other.to_string(),
            })
            .unwrap_or_else(|| "?".to_string())
    }

    /// The modifier labels in display order, e.g. `["Ctrl", "Shift"]`.
    pub fn modifier_labels(&self) -> Vec<&'static str> {
        let mut parts: Vec<&'static str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push("Win");
        }
        parts
    }

    /// Human-readable form for the tray menu, e.g. `Ctrl+Shift+Space`.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self
            .modifier_labels()
            .into_iter()
            .map(str::to_string)
            .collect();
        parts.push(self.key_label());
        parts.join("+")
    }

    /// Windows reserves a few combinations before any hook sees them. The
    /// control panel warns instead of pretending they will work.
    pub fn warning(&self) -> Option<&'static str> {
        match (self.ctrl, self.alt, self.shift, self.win, self.vk) {
            (false, false, false, true, 0x4C) => Some("Win+L locks Windows before FidelKeys sees it."),
            (false, false, false, true, 0x44) => Some("Win+D shows the desktop before FidelKeys sees it."),
            (false, false, false, true, 0x45) => Some("Win+E opens Explorer before FidelKeys sees it."),
            (false, false, false, true, 0x52) => Some("Win+R opens Run before FidelKeys sees it."),
            (false, false, false, true, 0x49) => Some("Win+I opens Settings before FidelKeys sees it."),
            (false, false, false, true, 0x58) => Some("Win+X opens the quick-link menu before FidelKeys sees it."),
            (false, false, false, true, 0x53) => Some("Win+S opens Search before FidelKeys sees it."),
            (false, false, false, true, 0x41) => Some("Win+A opens the action center before FidelKeys sees it."),
            (false, false, false, true, 0x20) => Some("Win+Space switches the Windows keyboard layout itself."),
            (false, true, false, false, 0x73) => Some("Alt+F4 closes the focused window before FidelKeys sees it."),
            (false, true, false, false, 0x20) => Some("Alt+Space opens the window menu before FidelKeys sees it."),
            (true, false, false, false, 0x1B) => Some("Ctrl+Esc opens the Start menu before FidelKeys sees it."),
            (true, false, true, false, 0x1B) => Some("Ctrl+Shift+Esc opens Task Manager before FidelKeys sees it."),
            _ => None,
        }
    }

    /// Canonical settings-file form, e.g. `ctrl+shift+space`.
    pub fn to_config_string(&self) -> String {
        self.label().to_ascii_lowercase()
    }

    /// Do the currently held modifiers and pressed key match this hotkey?
    #[allow(clippy::too_many_arguments)]
    pub fn matches(&self, ctrl: bool, alt: bool, shift: bool, win: bool, vk: u16) -> bool {
        self.vk == vk
            && self.ctrl == ctrl
            && self.alt == alt
            && self.shift == shift
            && self.win == win
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid_and_avoids_alt() {
        let hk = Hotkey::default();
        assert!(hk.ctrl && hk.shift && !hk.alt && !hk.win);
        assert_eq!(hk.vk, 0x20);
        assert_eq!(hk.label(), "Ctrl+Shift+Space");
        assert_eq!(hk.to_config_string(), "ctrl+shift+space");
    }

    #[test]
    fn parses_letters_case_and_spacing() {
        let hk = Hotkey::parse(" Ctrl + Alt + A ").unwrap();
        assert!(hk.ctrl && hk.alt && !hk.shift && !hk.win);
        assert_eq!(hk.vk, 0x41);
        assert_eq!(hk.label(), "Ctrl+Alt+A");
        assert_eq!(hk.to_config_string(), "ctrl+alt+a");
    }

    #[test]
    fn parses_function_digit_and_symbol_keys() {
        assert_eq!(Hotkey::parse("win+f12").unwrap().label(), "Win+F12");
        assert_eq!(Hotkey::parse("ctrl+7").unwrap().label(), "Ctrl+7");
        assert_eq!(Hotkey::parse("alt+`").unwrap().label(), "Alt+`");
        assert_eq!(Hotkey::parse("ctrl+alt+[").unwrap().label(), "Ctrl+Alt+[");
        assert!(Hotkey::parse("ctrl+enter").is_err());
    }

    #[test]
    fn rejects_hotkeys_that_would_eat_plain_typing() {
        assert!(Hotkey::parse("a").is_err());
        assert!(Hotkey::parse("shift+a").is_err());
        assert!(Hotkey::parse("").is_err());
        assert!(Hotkey::parse("ctrl+alt").is_err());
        assert!(Hotkey::parse("ctrl+alt+").is_err());
        assert!(Hotkey::parse("hyper+a").is_err());
        assert!(Hotkey::parse("ctrl+nosuchkey").is_err());
    }

    #[test]
    fn matches_requires_exact_modifier_set() {
        let hk = Hotkey::parse("ctrl+alt+a").unwrap();
        assert!(hk.matches(true, true, false, false, 0x41));
        assert!(!hk.matches(true, true, true, false, 0x41));
        assert!(!hk.matches(true, false, false, false, 0x41));
        assert!(!hk.matches(true, true, false, false, 0x42));
    }

    #[test]
    fn from_parts_rejects_what_parse_rejects() {
        assert_eq!(
            Hotkey::from_parts(true, false, true, false, 0x20).unwrap().label(),
            "Ctrl+Shift+Space"
        );
        assert!(Hotkey::from_parts(false, false, true, false, 0x20).is_none());
        assert!(Hotkey::from_parts(true, false, false, false, 0x0D).is_none());
        assert!(Hotkey::from_parts(false, false, false, false, 0x41).is_none());
    }

    #[test]
    fn key_label_and_modifiers_are_reported_separately() {
        let hk = Hotkey::parse("ctrl+shift+space").unwrap();
        assert_eq!(hk.key_label(), "Space");
        assert_eq!(hk.modifier_labels(), vec!["Ctrl", "Shift"]);
        assert_eq!(hk.label(), "Ctrl+Shift+Space");
    }

    #[test]
    fn reserved_combinations_carry_a_warning() {
        assert!(Hotkey::parse("win+l").unwrap().warning().is_some());
        assert!(Hotkey::parse("alt+f4").unwrap().warning().is_some());
        assert!(Hotkey::parse("ctrl+shift+space").unwrap().warning().is_none());
        assert!(Hotkey::parse("ctrl+alt+a").unwrap().warning().is_none());
    }
}
