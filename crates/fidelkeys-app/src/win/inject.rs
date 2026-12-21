//! Typing text into whichever window has keyboard focus, via `SendInput`
//! with `KEYEVENTF_UNICODE`.
//!
//! Every injected event carries [`FIDELKEYS_MAGIC`] in `dwExtraInfo`, which
//! is how our keyboard hook recognises (and passes through) its own output
//! instead of translating it a second time.

use std::mem::size_of;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, VIRTUAL_KEY,
};

use super::FIDELKEYS_MAGIC;

/// Type `text` into the focused application. Does nothing for empty text.
pub fn send_text(text: &str) {
    if text.is_empty() {
        return;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut inputs: Vec<INPUT> = Vec::with_capacity(units.len() * 2);
    for unit in units {
        inputs.push(unicode_input(unit, KEYEVENTF_UNICODE));
        inputs.push(unicode_input(unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    // If another process has raised its input privilege above ours (an
    // elevated window), Windows drops the input and SendInput returns a short
    // count. There is nothing useful to retry, so the text is simply lost;
    // this is one of the documented v1 limitations.
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    let _ = sent;
}

fn unicode_input(unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: FIDELKEYS_MAGIC,
            },
        },
    }
}
