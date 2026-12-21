//! US QWERTY translation table: Windows virtual-key code + Shift -> character.
//!
//! Pure Rust: virtual-key codes are just numbers. Caps Lock is intentionally
//! not consulted; in Amharic modes only Shift decides upper/lower case.

/// Map a virtual-key code and Shift state to the character it types on a
/// standard US QWERTY keyboard. Returns `None` for keys that are not
/// printable characters (navigation keys, function keys, numpad, ...).
pub fn char_for_vk(vk: u32, shift: bool) -> Option<char> {
    let c = match vk {
        // Letters A..Z
        0x41..=0x5A => {
            let lower = (vk as u8 - 0x41 + b'a') as char;
            if shift {
                lower.to_ascii_uppercase()
            } else {
                lower
            }
        }
        // Top-row digits
        0x30..=0x39 => {
            if shift {
                const SHIFTED: [char; 10] = [')', '!', '@', '#', '$', '%', '^', '&', '*', '('];
                SHIFTED[(vk - 0x30) as usize]
            } else {
                (b'0' + (vk as u8 - 0x30)) as char
            }
        }
        // OEM punctuation
        0xBA => pick(shift, ';', ':'),   // VK_OEM_1
        0xBB => pick(shift, '=', '+'),   // VK_OEM_PLUS
        0xBC => pick(shift, ',', '<'),   // VK_OEM_COMMA
        0xBD => pick(shift, '-', '_'),   // VK_OEM_MINUS
        0xBE => pick(shift, '.', '>'),   // VK_OEM_PERIOD
        0xBF => pick(shift, '/', '?'),   // VK_OEM_2
        0xC0 => pick(shift, '`', '~'),   // VK_OEM_3
        0xDB => pick(shift, '[', '{'),   // VK_OEM_4
        0xDC => pick(shift, '\\', '|'),  // VK_OEM_5
        0xDD => pick(shift, ']', '}'),   // VK_OEM_6
        0xDE => pick(shift, '\'', '"'),  // VK_OEM_7
        0xE2 => pick(shift, '\\', '|'),  // VK_OEM_102 (ISO extra key)
        _ => return None,
    };
    Some(c)
}

fn pick(shift: bool, plain: char, shifted: char) -> char {
    if shift {
        shifted
    } else {
        plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_shift_only() {
        assert_eq!(char_for_vk(0x41, false), Some('a'));
        assert_eq!(char_for_vk(0x41, true), Some('A'));
        assert_eq!(char_for_vk(0x53, false), Some('s'));
        assert_eq!(char_for_vk(0x53, true), Some('S'));
        assert_eq!(char_for_vk(0x5A, true), Some('Z'));
    }

    #[test]
    fn digits_and_their_shifted_symbols() {
        assert_eq!(char_for_vk(0x31, false), Some('1'));
        assert_eq!(char_for_vk(0x31, true), Some('!'));
        assert_eq!(char_for_vk(0x33, true), Some('#'));
        assert_eq!(char_for_vk(0x30, false), Some('0'));
        assert_eq!(char_for_vk(0x30, true), Some(')'));
    }

    #[test]
    fn oem_punctuation_needed_by_the_profiles() {
        // Power Ge'ez uses brackets for ancient alternates and . , : < > " '
        assert_eq!(char_for_vk(0xDB, false), Some('['));
        assert_eq!(char_for_vk(0xDB, true), Some('{'));
        assert_eq!(char_for_vk(0xBE, false), Some('.'));
        assert_eq!(char_for_vk(0xBE, true), Some('>'));
        assert_eq!(char_for_vk(0xBC, false), Some(','));
        assert_eq!(char_for_vk(0xBC, true), Some('<'));
        assert_eq!(char_for_vk(0xBA, false), Some(';'));
        assert_eq!(char_for_vk(0xBA, true), Some(':'));
        assert_eq!(char_for_vk(0xDE, false), Some('\''));
        assert_eq!(char_for_vk(0xDE, true), Some('"'));
        assert_eq!(char_for_vk(0xBD, true), Some('_'));
    }

    #[test]
    fn non_printable_keys_are_not_translated() {
        assert_eq!(char_for_vk(0x20, false), None); // Space is handled separately
        assert_eq!(char_for_vk(0x0D, false), None); // Enter
        assert_eq!(char_for_vk(0x25, false), None); // Left arrow
        assert_eq!(char_for_vk(0x70, false), None); // F1
        assert_eq!(char_for_vk(0x60, false), None); // Numpad 0
    }
}
