//! The global low-level keyboard hook (`WH_KEYBOARD_LL`).
//!
//! This is only the thin Win32 shell around [`crate::policy`]: Windows hands
//! the hook procedure a key event, we read a snapshot of the held modifiers,
//! ask the pure [`KeyTracker`](crate::policy::KeyTracker) what to do, inject
//! any finished text, and then swallow the key or pass it on with
//! `CallNextHookEx`.

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, PostMessageW, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP,
    WM_XBUTTONDOWN,
};

use super::{
    commit_pending, inject, sync_commit_timer, with_app, FIDELKEYS_MAGIC, WM_APP_MODE_CHANGED,
};
use crate::policy::{is_modifier_key, session_key_for, Modifiers};
use crate::session::SessionKey;
use crate::ui::Capture;

// Virtual-key codes used only for reading the modifier state.
const VK_SHIFT: u32 = 0x10;
const VK_CONTROL: u32 = 0x11;
const VK_MENU: u32 = 0x12;
const VK_LWIN: u32 = 0x5B;
const VK_RWIN: u32 = 0x5C;
const VK_LSHIFT: u32 = 0xA0;
const VK_RSHIFT: u32 = 0xA1;
const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LMENU: u32 = 0xA4;
const VK_RMENU: u32 = 0xA5;

fn key_down(vk: u32) -> bool {
    // High bit set = the key is down right now. Modifiers were pressed
    // before the key we are looking at, so their async state is up to date.
    unsafe { GetAsyncKeyState(vk as i32) as u16 & 0x8000 != 0 }
}

fn current_modifiers() -> Modifiers {
    Modifiers {
        ctrl: key_down(VK_CONTROL) || key_down(VK_LCONTROL) || key_down(VK_RCONTROL),
        alt: key_down(VK_MENU) || key_down(VK_LMENU) || key_down(VK_RMENU),
        shift: key_down(VK_SHIFT) || key_down(VK_LSHIFT) || key_down(VK_RSHIFT),
        win: key_down(VK_LWIN) || key_down(VK_RWIN),
    }
}

/// The hook procedure itself. Called by Windows for every keyboard event.
///
/// Safety: `lparam` points to a `KBDLLHOOKSTRUCT` supplied by Windows.
pub unsafe extern "system" fn keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 || lparam.0 == 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);

    // Our own injected Unicode text: let it through untouched, and do not
    // touch any state (this call can arrive nested inside `SendInput`).
    if info.dwExtraInfo == FIDELKEYS_MAGIC {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let swallow = match wparam.0 as u32 {
        WM_KEYDOWN | WM_SYSKEYDOWN => on_key_down(info.vkCode),
        WM_KEYUP | WM_SYSKEYUP => on_key_up(info.vkCode),
        _ => false,
    };

    if swallow {
        // Non-zero tells Windows the key was handled and must not reach the
        // focused application or any other hook.
        LRESULT(1)
    } else {
        CallNextHookEx(None, code, wparam, lparam)
    }
}

fn on_key_down(vk: u32) -> bool {
    let mods = current_modifiers();
    let foreground = unsafe { GetForegroundWindow() };

    // The control panel gets first say while it is the foreground window:
    // the hotkey recorder needs raw keys, the key-map search box wants plain
    // characters, and the Try-it box feeds its own two preview engines.
    // FidelKeys never translates keys aimed at its own panel and never
    // injects text into it.
    let (panel_foreground, capture) = with_app(|app| {
        let focused = !app.ui.hwnd.0.is_null() && foreground == app.ui.hwnd;
        (focused, app.ui.capture(focused))
    })
    .unwrap_or((false, Capture::None));

    if panel_foreground {
        let hotkey_pressed = with_app(|app| {
            let hk = app.session.hotkey();
            hk.vk as u32 == vk && hk.matches(mods.ctrl, mods.alt, mods.shift, mods.win, vk as u16)
        })
        .unwrap_or(false);

        match capture {
            // The recorder sees every key; the search box receives raw text.
            Capture::Recorder | Capture::Raw => return false,
            Capture::Preview => {
                if hotkey_pressed {
                    // Fall through to the normal policy so the mode toggles.
                } else {
                    // Modifiers and shortcuts behave normally inside the panel.
                    if is_modifier_key(vk) || mods.ctrl || mods.alt || mods.win {
                        return false;
                    }
                    let key = session_key_for(vk, mods.shift);
                    if key == SessionKey::Other {
                        return false;
                    }
                    let panel = with_app(|app| {
                        app.ui.preview.feed(key);
                        app.hook.mark_swallowed(vk, true);
                        app.ui.hwnd
                    })
                    .unwrap_or_default();
                    if !panel.0.is_null() {
                        unsafe {
                            let _ = InvalidateRect(panel, None, false);
                        }
                    }
                    return true;
                }
            }
            Capture::None => {
                // No field wants typed text: only the global hotkey is ours;
                // everything else reaches the panel untouched.
                if !hotkey_pressed {
                    return false;
                }
            }
        }
    }

    // Borrow the state only long enough to decide. All Win32 calls that can
    // re-enter this thread (SendInput, PostMessageW) happen after the borrow
    // is released.
    let decision = with_app(|app| {
        let decision = app.hook.on_key_down(&mut app.session, vk, mods);
        (decision, app.hwnd)
    });
    let Some((decision, hwnd)) = decision else {
        // State not ready: let the key through rather than eat it.
        return false;
    };

    // Flushed text belongs to the previous app; when the panel is focused
    // there is no document to type into, so the flush is simply dropped.
    if !panel_foreground && !decision.inject.is_empty() {
        inject::send_text(&decision.inject);
    }
    if decision.mode_changed {
        // Refresh the tray icon and save settings from the message loop,
        // off the hook's critical path.
        let _ = unsafe { PostMessageW(hwnd, WM_APP_MODE_CHANGED, WPARAM(0), LPARAM(0)) };
    }
    // Keep the idle timer in step with the buffer: keys left waiting are
    // committed once the user stops typing.
    sync_commit_timer();
    decision.swallow
}

fn on_key_up(vk: u32) -> bool {
    with_app(|app| app.hook.on_key_up(&app.session, vk)).unwrap_or(false)
}

/// The low-level mouse hook: commit buffered text *before* the click reaches
/// the application, so the letter lands where it was typed rather than at the
/// new caret or in the next window. Mouse events are never swallowed.
///
/// Safety: `lparam` points to an `MSLLHOOKSTRUCT` supplied by Windows.
pub unsafe extern "system" fn mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        // Never react to our own (hypothetical) injected mouse events.
        if info.dwExtraInfo != FIDELKEYS_MAGIC
            && matches!(
                wparam.0 as u32,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
            )
        {
            // The user can turn this off in the control panel; the idle timer
            // still commits buffered text either way.
            let commit = with_app(|app| app.settings.commit_on_click).unwrap_or(true);
            if commit {
                commit_pending();
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}
