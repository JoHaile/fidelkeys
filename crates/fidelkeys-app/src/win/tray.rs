//! Notification-area (tray) icon and the hidden window's procedure.

use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DefWindowProcW, DestroyMenu, DestroyWindow, GetCursorPos,
    GetForegroundWindow, HICON, HMENU, PostMessageW, PostQuitMessage, SetForegroundWindow,
    TrackPopupMenu, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL,
    WM_RBUTTONUP, WM_TIMER,
};

use super::{
    commit_pending, cycle_from_tray, panel, pcwstr, refresh_tray, save_settings, select_mode,
    taskbar_created_message, toggle_from_tray, wide, with_app, COMMIT_TIMER_ID,
    WM_APP_MODE_CHANGED, WM_APP_QUIT, WM_TRAYICON,
};
use crate::session::Mode;
use crate::trayclick::TrayEvent;

// Notification-area callbacks for an icon registered with NOTIFYICON_VERSION_4
// (WM_USER and WM_USER + 1). Legacy icons send WM_LBUTTONUP instead; both are
// accepted and folded into one click by the gate.
const NIN_SELECT: u32 = 0x0400;
const NIN_KEYSELECT: u32 = 0x0401;

// Menu command ids.
const ID_ENGLISH: u32 = 1;
const ID_SERA: u32 = 2;
const ID_POWER: u32 = 3;
const ID_SWITCH: u32 = 4;
const ID_EXIT: u32 = 5;
const ID_SETTINGS: u32 = 6;

/// A tray icon belonging to a window: enough to add, change or remove it.
#[derive(Debug, Clone, Copy)]
pub struct NotifyIcon {
    hwnd: HWND,
    id: u32,
    callback_msg: u32,
}

impl NotifyIcon {
    pub fn new(hwnd: HWND, id: u32, callback_msg: u32) -> Self {
        Self {
            hwnd,
            id,
            callback_msg,
        }
    }

    fn data(&self, icon: HICON, tip: &str) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW::default();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = self.id;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = self.callback_msg;
        data.hIcon = icon;
        // szTip holds up to 127 characters plus the terminating NUL.
        let units: Vec<u16> = tip.encode_utf16().take(127).collect();
        data.szTip[..units.len()].copy_from_slice(&units);
        data
    }

    /// Add the icon. If Explorer is not ready yet this is a quiet no-op; the
    /// icon is added the next time the tray is refreshed.
    pub fn add(&self, icon: HICON, tip: &str) {
        let data = self.data(icon, tip);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
        }
    }

    /// Change the icon and tooltip. If the icon is not in the tray (for
    /// example after Explorer restarted), add it again.
    pub fn update(&self, icon: HICON, tip: &str) {
        let data = self.data(icon, tip);
        let modified = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool();
        if !modified {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_ADD, &data);
            }
        }
    }

    /// Show a notification balloon from the tray icon. Quiet if notifications
    /// are turned off in Windows; it never blocks or fails the caller.
    pub fn balloon(&self, title: &str, text: &str) {
        let mut data = NOTIFYICONDATAW::default();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = self.id;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        // szInfoTitle holds 63 characters, szInfo holds 255, plus NUL.
        let title_units: Vec<u16> = title.encode_utf16().take(63).collect();
        data.szInfoTitle[..title_units.len()].copy_from_slice(&title_units);
        let text_units: Vec<u16> = text.encode_utf16().take(255).collect();
        data.szInfo[..text_units.len()].copy_from_slice(&text_units);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    /// Remove the icon from the notification area.
    pub fn remove(&self) {
        let mut data = NOTIFYICONDATAW::default();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = self.id;
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        }
    }
}

/// The hidden window's procedure. Called on the main thread by the message
/// loop (and, while a menu is open, by `TrackPopupMenu`).
pub unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Tray icon callback: LOWORD(lParam) is the mouse message (or, for an
    // icon registered with NOTIFYICON_VERSION_4, the notification event).
    if msg == WM_TRAYICON {
        let event = (lparam.0 as u32) & 0xFFFF;
        let tray_event = match event {
            WM_LBUTTONUP | NIN_SELECT | NIN_KEYSELECT => TrayEvent::Click,
            WM_LBUTTONDBLCLK => TrayEvent::DoubleClick,
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                show_menu(hwnd);
                return LRESULT(0);
            }
            _ => TrayEvent::Other,
        };
        // One physical click steps to the next mode, even when Windows
        // reports it as a double-click or as more than one notification.
        let toggle = with_app(|app| app.tray_click.accept(tray_event)).unwrap_or(false);
        if toggle {
            cycle_from_tray();
        }
        return LRESULT(0);
    }

    // Posted by the keyboard hook after the hotkey switched the mode.
    if msg == WM_APP_MODE_CHANGED {
        refresh_tray();
        save_settings();
        panel::refresh_if_open();
        let info = with_app(|app| {
            if !app.settings.notify_on_switch {
                return None;
            }
            Some((app.tray, app.session.mode().display_name()))
        })
        .flatten();
        if let Some((tray, name)) = info {
            let panel = with_app(|app| app.ui.hwnd).unwrap_or_default();
            let foreground = GetForegroundWindow();
            if panel.0.is_null() || foreground != panel {
                tray.balloon("FidelKeys", &format!("Typing: {name}"));
            }
        }
        return LRESULT(0);
    }

    // A clean shutdown requested from the control panel's close button.
    if msg == WM_APP_QUIT {
        panel::destroy();
        let _ = DestroyWindow(hwnd);
        return LRESULT(0);
    }

    // The idle commit timer fired: the user stopped typing, so the keys still
    // in the buffer are certain and are written to the document now.
    if msg == WM_TIMER && wparam.0 == COMMIT_TIMER_ID {
        commit_pending();
        return LRESULT(0);
    }

    // Explorer started or restarted: the tray icon has to be added again.
    let taskbar_created = taskbar_created_message();
    if taskbar_created != 0 && msg == taskbar_created {
        refresh_tray();
        return LRESULT(0);
    }

    match msg {
        WM_CLOSE => {
            // Destroys the window, which sends WM_DESTROY and ends the loop.
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Show the right-click menu at the cursor and act on the choice.
///
/// No app state is borrowed while the menu is open: `TrackPopupMenu` runs
/// its own message loop and can re-enter this window procedure.
unsafe fn show_menu(hwnd: HWND) {
    let Some((mode, hotkey_label)) =
        with_app(|app| (app.session.mode(), app.session.hotkey().label()))
    else {
        return;
    };

    let Ok(menu) = CreatePopupMenu() else {
        return;
    };

    let settings = wide("Settings…");
    let english = wide("English");
    let sera = wide("Amharic - Phonetic (SERA)");
    let power = wide("Amharic - Power Ge'ez");
    let switch = wide(&format!("Switch English / Amharic\t{hotkey_label}"));
    let exit = wide("Exit");

    let _ = AppendMenuW(menu, MF_STRING, ID_SETTINGS as usize, pcwstr(&settings));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = append_item(menu, &english, ID_ENGLISH, mode == Mode::English);
    let _ = append_item(menu, &sera, ID_SERA, mode == Mode::Sera);
    let _ = append_item(menu, &power, ID_POWER, mode == Mode::Power);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_SWITCH as usize, pcwstr(&switch));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_EXIT as usize, pcwstr(&exit));

    let mut point = POINT { x: 0, y: 0 };
    let _ = GetCursorPos(&mut point);
    // Required so the menu closes properly when the user clicks elsewhere.
    let _ = SetForegroundWindow(hwnd);
    let chosen = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        point.x,
        point.y,
        0,
        hwnd,
        None,
    )
    .0 as u32;
    // Documented follow-up so the next click dismisses the menu cleanly.
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);

    match chosen {
        ID_ENGLISH => select_mode(Mode::English),
        ID_SERA => select_mode(Mode::Sera),
        ID_POWER => select_mode(Mode::Power),
        ID_SWITCH => toggle_from_tray(),
        ID_SETTINGS => panel::open(),
        ID_EXIT => {
            let _ = DestroyWindow(hwnd);
        }
        _ => {} // menu dismissed without a choice
    }
}

unsafe fn append_item(
    menu: HMENU,
    text: &[u16],
    id: u32,
    checked: bool,
) -> windows::core::Result<()> {
    let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    AppendMenuW(menu, flags, id as usize, pcwstr(text))
}
