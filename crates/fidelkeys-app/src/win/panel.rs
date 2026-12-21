//! The control panel window: a real top-level Win32 window with the system
//! title bar (dark via DWM), the panel painted with Direct2D/DirectWrite into
//! the window surface, and all input forwarded to [`crate::ui::Ui`].
//!
//! It lives on the same thread and message loop as the hooks and the tray
//! icon, so it needs no locks and can touch the app state directly.

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    GetLastError, BOOL, ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT,
    RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR,
    DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, InvalidateRect, ScreenToClient, HBRUSH, PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect,
    GetCursorPos, IsIconic, IsWindow, KillTimer, LoadCursorW, RegisterClassExW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW,
    UnregisterClassW, CS_HREDRAW, CS_VREDRAW, IDC_ARROW, IDC_HAND, IDC_IBEAM, MINMAXINFO,
    SC_MINIMIZE, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOZORDER,
    SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, WA_INACTIVE, WINDOW_EX_STYLE, WM_ACTIVATE,
    WM_CHAR, WM_CLOSE, WM_CREATE, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN,
    WM_KEYUP, WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCMOUSEMOVE, WM_PAINT, WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW, WNDCLASS_STYLES, WS_OVERLAPPEDWINDOW,
    HTCLIENT,
};

use super::{pcwstr, save_settings, show_error, wide, with_app, App};
use crate::hotkey::Hotkey;
use crate::policy::{is_modifier_key, Modifiers};
use crate::ui::theme::Metrics;
use crate::ui::{Action, Hit, PaintOutcome, View};

pub const PANEL_CLASS: &str = "FidelKeys.Panel";
pub const PANEL_TITLE: &str = "FidelKeys";
const CARET_TIMER: usize = 3;
const ANIM_TIMER: usize = 4;
const ANIM_INTERVAL_MS: u32 = 16;
const CARET_INTERVAL_MS: u32 = 530;
const MIN_WIDTH: i32 = 640;
const MIN_HEIGHT: i32 = 460;

fn start_caret_timer(hwnd: HWND) {
    unsafe {
        SetTimer(hwnd, CARET_TIMER, CARET_INTERVAL_MS, None);
    }
}

/// Honour Windows' "Show animations" accessibility setting.
fn disable_animations() -> bool {
    let mut enabled: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut i32 as *mut c_void),
            Default::default(),
        )
    };
    ok.is_ok() && enabled == 0
}

/// Show and focus the panel (whether it was hidden in the tray or iconic).
fn show_panel(hwnd: HWND) {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);
    }
    start_caret_timer(hwnd);
    let reduce = disable_animations();
    with_app(|app| {
        app.ui.reduce_motion = reduce;
        app.ui.on_show();
    });
    refresh(hwnd);
}

/// Hide the panel in the notification area without quitting.
unsafe fn hide_to_tray(hwnd: HWND) {
    let _ = KillTimer(hwnd, ANIM_TIMER);
    let _ = KillTimer(hwnd, CARET_TIMER);
    with_app(|app| {
        app.ui.hover = None;
        app.ui.pressed = None;
        app.ui.dragging_delay = false;
        app.ui.recorder.cancel();
    });
    let _ = ShowWindow(hwnd, SW_HIDE);
}

/// Open the control panel, creating the window the first time.
pub fn open() {
    let existing = with_app(|app| app.ui.hwnd).unwrap_or_default();
    if !existing.0.is_null() && unsafe { IsWindow(existing).as_bool() } {
        show_panel(existing);
        return;
    }
    match create() {
        Ok(hwnd) => {
            show_panel(hwnd);
        }
        Err(message) => {
            show_error(&format!("Could not open the FidelKeys control panel.\n{message}"));
        }
    }
}

/// Remember the panel's client size (in logical pixels) so the next open
/// restores it. Called before the window is destroyed.
unsafe fn remember_size(hwnd: HWND) {
    let mut rc = RECT::default();
    if GetClientRect(hwnd, &mut rc).is_err() {
        return;
    }
    let width = rc.right - rc.left;
    let height = rc.bottom - rc.top;
    if width <= 0 || height <= 0 {
        return;
    }
    let dpi = GetDpiForWindow(hwnd);
    let dpi = if dpi == 0 { 96 } else { dpi } as f32;
    let logical_w = ((width as f32 * 96.0 / dpi).round() as i32).clamp(
        crate::settings::MIN_PANEL_WIDTH,
        crate::settings::MAX_PANEL_WIDTH,
    );
    let logical_h = ((height as f32 * 96.0 / dpi).round() as i32).clamp(
        crate::settings::MIN_PANEL_HEIGHT,
        crate::settings::MAX_PANEL_HEIGHT,
    );
    let changed = with_app(|app| {
        let next = (logical_w, logical_h);
        if app.settings.panel_size == next {
            false
        } else {
            app.settings.panel_size = next;
            true
        }
    })
    .unwrap_or(false);
    if changed {
        save_settings();
    }
}

/// Destroy the panel window (called on shutdown).
pub fn destroy() {
    let hwnd = with_app(|app| app.ui.hwnd).unwrap_or_default();
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        remember_size(hwnd);
    }
    with_app(|app| app.ui.hwnd = HWND::default());
    unsafe {
        if IsWindow(hwnd).as_bool() {
            let _ = DestroyWindow(hwnd);
        }
        let hmodule = GetModuleHandleW(None);
        if let Ok(module) = hmodule {
            let hinstance: HINSTANCE = module.into();
            let class_name = wide(PANEL_CLASS);
            let _ = UnregisterClassW(pcwstr(&class_name), hinstance);
        }
    }
}

fn create() -> Result<HWND, String> {
    let hmodule = unsafe { GetModuleHandleW(None) }
        .map_err(|e| format!("Windows error 0x{:08X}", e.code().0))?;
    let hinstance: HINSTANCE = hmodule.into();

    let class_name = wide(PANEL_CLASS);
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: WNDCLASS_STYLES(CS_HREDRAW.0 | CS_VREDRAW.0),
        lpfnWndProc: Some(panel_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: with_app(|app| app.icons.for_mode(app.session.mode())).unwrap_or_default(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
        hbrBackground: HBRUSH::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: pcwstr(&class_name),
        hIconSm: with_app(|app| app.icons.for_mode(app.session.mode())).unwrap_or_default(),
    };
    let atom = unsafe { RegisterClassExW(&wc) };
    if atom == 0 {
        let error = unsafe { GetLastError() };
        if error != ERROR_CLASS_ALREADY_EXISTS {
            return Err(format!("Could not register the panel window class (Windows error {}).", error.0));
        }
    }

    // Size and centre in the work area using the system DPI.
    let dpi = unsafe { GetDpiForSystem() };
    let m = Metrics::new(dpi);
    let (logical_w, logical_h) = with_app(|app| app.settings.panel_size).unwrap_or((860, 660));
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: m.px(logical_w),
        bottom: m.px(logical_h),
    };
    let _ = unsafe {
        AdjustWindowRectEx(
            &mut rc,
            WS_OVERLAPPEDWINDOW,
            BOOL(0),
            WINDOW_EX_STYLE(0),
        )
    };
    let window_w = rc.right - rc.left;
    let window_h = rc.bottom - rc.top;

    let mut work = RECT::default();
    let _ = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut RECT as *mut c_void),
            Default::default(),
        )
    };
    let (work_w, work_h) = if work.right > work.left && work.bottom > work.top {
        (work.right - work.left, work.bottom - work.top)
    } else {
        (m.px(1280), m.px(720))
    };
    let x = work.left + ((work_w - window_w) / 2).max(0);
    let y = work.top + ((work_h - window_h) / 2).max(0);

    let title = wide(PANEL_TITLE);
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            pcwstr(&class_name),
            pcwstr(&title),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            window_w,
            window_h,
            None,
            None,
            hinstance,
            None,
        )
    }
    .map_err(|e| format!("Could not create the control panel window (Windows error 0x{:08X}).", e.code().0))?;

    with_app(|app| {
        app.ui.hwnd = hwnd;
        app.ui.dpi = unsafe { GetDpiForWindow(hwnd) };
        app.ui.on_show();
    });
    Ok(hwnd)
}

/// Invalidate the whole panel so it repaints.
pub fn refresh(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }
}

/// Repaint the panel from the current app state (used when a hotkey, mode or
/// setting changed from outside the panel).
pub fn refresh_if_open() {
    let hwnd = with_app(|app| app.ui.hwnd).unwrap_or_default();
    if !hwnd.0.is_null() {
        refresh(hwnd);
    }
}

unsafe fn apply_dark_titlebar(hwnd: HWND) {
    let on: i32 = 1;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &on as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );
    // Windows 11 rounds the window corners; Windows 10 ignores this.
    let corner = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corner as *const DWM_WINDOW_CORNER_PREFERENCE as *const c_void,
        size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
    );
    // Windows 11: make the caption and border match the panel palette.
    // DWM colours are COLORREF (0x00BBGGRR).
    let caption: u32 = 0x0018_1514; // theme::BG      rgb(20, 21, 24)
    let text: u32 = 0x00F8_F5F4; //    theme::TEXT    rgb(244, 245, 248)
    let border: u32 = 0x0047_3D38; //  theme::BORDER  rgb(56, 61, 71)
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_CAPTION_COLOR,
        &caption as *const u32 as *const c_void,
        4,
    );
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_TEXT_COLOR, &text as *const u32 as *const c_void, 4);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR,
        &border as *const u32 as *const c_void,
        4,
    );
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let _ = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let width = rc.right - rc.left;
    let height = rc.bottom - rc.top;
    let mut outcome = PaintOutcome::default();
    if width > 0 && height > 0 {
        outcome = with_app(|app| {
            let App {
                ui,
                session,
                settings,
                settings_path,
                ..
            } = app;
            let view = View {
                session,
                settings,
                version: env!("CARGO_PKG_VERSION"),
                settings_path: settings_path.as_deref(),
            };
            ui.paint_window(hwnd, width, height, &view)
        })
        .unwrap_or_default();
    }
    let _ = EndPaint(hwnd, &ps);

    if outcome.repaint {
        // The Direct2D target was lost (display change, sleep/resume...).
        // The next paint recreates it.
        refresh(hwnd);
    }
    if outcome.animating {
        SetTimer(hwnd, ANIM_TIMER, ANIM_INTERVAL_MS, None);
    } else {
        let _ = KillTimer(hwnd, ANIM_TIMER);
    }
    if outcome.failed {
        let first = with_app(|app| {
            if app.ui.gfx_failure_reported {
                false
            } else {
                app.ui.gfx_failure_reported = true;
                true
            }
        })
        .unwrap_or(false);
        if first {
            show_error(
                "FidelKeys could not start Direct2D to draw the control panel on this system.\n\
                 Typing still works; the panel may be blank.",
            );
        }
    } else {
        with_app(|app| app.ui.gfx_failure_reported = false);
    }
}

fn current_modifiers() -> Modifiers {
    let down = |vk: i32| unsafe { (GetKeyState(vk) as u16 & 0x8000) != 0 };
    Modifiers {
        ctrl: down(0x11),
        alt: down(0x12),
        shift: down(0x10),
        win: down(0x5B) || down(0x5C),
    }
}

fn lparam_xy(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

/// The window procedure of the control panel.
pub unsafe extern "system" fn panel_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_CREATE => {
            apply_dark_titlebar(hwnd);
            LRESULT(0)
        }
        WM_SYSCOMMAND => {
            if (wparam.0 & 0xFFF0) as u32 == SC_MINIMIZE {
                hide_to_tray(hwnd);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SIZE => {
            refresh(hwnd);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            let reduce = disable_animations();
            with_app(|app| app.ui.reduce_motion = reduce);
            refresh(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            let dpi = GetDpiForWindow(hwnd);
            let m = Metrics::new(dpi);
            info.ptMinTrackSize.x = m.px(MIN_WIDTH);
            info.ptMinTrackSize.y = m.px(MIN_HEIGHT);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            let suggested = &*(lparam.0 as *const RECT);
            with_app(|app| {
                app.ui.dpi = new_dpi;
                app.ui.on_show();
            });
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            refresh(hwnd);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == CARET_TIMER {
                let active = with_app(|app| {
                    app.ui.caret_on = !app.ui.caret_on;
                    app.ui.preview_focus || app.ui.search_focus
                })
                .unwrap_or(false);
                if active {
                    refresh(hwnd);
                }
            } else if wparam.0 == ANIM_TIMER {
                // Repaint one animation frame; the paint pass stops the timer
                // once every transition has settled, so idle CPU stays at 0.
                refresh(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (x, y) = lparam_xy(lparam);
            let (hover_changed, action) = with_app(|app| {
                let hover_changed = app.ui.update_hover(x, y);
                let action = if app.ui.dragging_delay {
                    app.ui.drag(x)
                } else {
                    Action::None
                };
                (hover_changed, action)
            })
            .unwrap_or((false, Action::None));
            if action != Action::None {
                apply(hwnd, action);
            } else if hover_changed {
                refresh(hwnd);
            }
            LRESULT(0)
        }
        WM_NCMOUSEMOVE => {
            let changed = with_app(|app| {
                let had = app.ui.hover.is_some();
                app.ui.hover = None;
                had
            })
            .unwrap_or(false);
            if changed {
                refresh(hwnd);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            let _ = SetFocus(hwnd);
            let (x, y) = lparam_xy(lparam);
            let action = with_app(|app| app.ui.click(x, y)).unwrap_or(Action::None);
            apply(hwnd, action);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, _) = lparam_xy(lparam);
            let action = with_app(|app| app.ui.release(x)).unwrap_or(Action::None);
            apply(hwnd, action);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            let steps = delta / 120;
            if steps != 0 {
                let changed = with_app(|app| app.ui.scroll_by(-steps * 64)).unwrap_or(false);
                if changed {
                    refresh(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let area = (lparam.0 & 0xFFFF) as u32;
            if area == HTCLIENT {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt).is_ok() {
                    let _ = ScreenToClient(hwnd, &mut pt);
                    let hit = with_app(|app| app.ui.hit_test(pt.x, pt.y)).unwrap_or(None);
                    let cursor = match hit {
                        Some(Hit::TryIt) | Some(Hit::SearchField) => IDC_IBEAM,
                        Some(_) => IDC_HAND,
                        None => IDC_ARROW,
                    };
                    if let Ok(handle) = LoadCursorW(None, cursor) {
                        SetCursor(handle);
                    }
                }
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            // Alt shortcuts (Alt+F4, Alt+Space, ...) keep their normal
            // meaning unless the recorder is deliberately capturing them.
            let recording = with_app(|app| app.ui.recorder.is_recording()).unwrap_or(false);
            let mods = current_modifiers();
            if msg == WM_SYSKEYDOWN && (mods.alt || mods.win) && !recording {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            handle_key(hwnd, wparam.0 as u32);
            LRESULT(0)
        }
        WM_KEYUP | WM_SYSKEYUP => {
            // While recording, releasing a modifier updates the live keycaps.
            let changed = with_app(|app| {
                if app.ui.recorder.is_recording() {
                    app.ui.recorder.note_modifier(current_modifiers());
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if changed {
                refresh(hwnd);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            handle_char(hwnd, wparam.0 as u32);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            cancel_recording();
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                // Leaving the panel cancels a recording and releases any text
                // box, so returning never traps the keyboard in the preview.
                with_app(|app| {
                    app.ui.recorder.cancel();
                    app.ui.preview_focus = false;
                    app.ui.search_focus = false;
                    app.ui.hover = None;
                    app.ui.pressed = None;
                    app.ui.dragging_delay = false;
                });
                refresh(hwnd);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            // Closing the panel stops FidelKeys (see the plan / README).
            super::quit_app();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn cancel_recording() {
    let changed = with_app(|app| {
        if app.ui.recorder.is_recording() {
            app.ui.recorder.cancel();
            true
        } else {
            false
        }
    })
    .unwrap_or(false);
    if changed {
        refresh_if_open();
    }
}

fn handle_key(hwnd: HWND, vk: u32) {
    let recording = with_app(|app| app.ui.recorder.is_recording()).unwrap_or(false);
    if recording {
        if vk == 0x1B {
            // Esc cancels recording and keeps the current shortcut.
            with_app(|app| app.ui.recorder.cancel());
            refresh(hwnd);
            return;
        }
        let mods = current_modifiers();
        let accepted = with_app(|app| {
            if is_modifier_key(vk) {
                app.ui.recorder.note_modifier(mods);
                None
            } else {
                app.ui.recorder.feed(vk, mods)
            }
        })
        .unwrap_or(None);
        if let Some(hotkey) = accepted {
            apply_hotkey(hotkey);
        }
        refresh(hwnd);
        return;
    }

    // A text field (the key-map search box) gets raw characters through
    // WM_CHAR; only Tab, Enter and Esc keep their navigation meaning.
    let search_focus = with_app(|app| app.ui.search_focus).unwrap_or(false);
    if search_focus {
        match vk {
            0x09 => {
                let back = current_modifiers().shift;
                if with_app(|app| app.ui.focus_next(back)).unwrap_or(false) {
                    refresh(hwnd);
                }
            }
            0x0D | 0x1B => {
                // Enter or Esc leaves the search box (the filter stays).
                with_app(|app| app.ui.search_focus = false);
                refresh(hwnd);
            }
            _ => {}
        }
        return;
    }

    // Ctrl/Alt/Win combinations are application shortcuts, never ours.
    let mods = current_modifiers();
    if mods.ctrl || mods.alt || mods.win {
        return;
    }

    match vk {
        0x09 => {
            // Tab / Shift+Tab
            let back = mods.shift;
            if with_app(|app| app.ui.focus_next(back)).unwrap_or(false) {
                refresh(hwnd);
            }
        }
        0x0D | 0x20 => {
            // Enter / Space activates the focused control.
            let action = with_app(|app| app.ui.activate_focus()).unwrap_or(Action::None);
            apply(hwnd, action);
        }
        0x25 | 0x27 => {
            // Left / Right nudge the focused slider.
            let direction = if vk == 0x25 { -1 } else { 1 };
            let action = with_app(|app| app.ui.nudge_focus(direction, &app.settings))
                .unwrap_or(Action::None);
            apply(hwnd, action);
        }
        0x1B => {
            // Esc: leave the preview / search / focus ring. Never quits.
            let changed = with_app(|app| {
                let had = app.ui.preview_focus || app.ui.search_focus || app.ui.key_focus.is_some();
                app.ui.preview_focus = false;
                app.ui.search_focus = false;
                app.ui.key_focus = None;
                had
            })
            .unwrap_or(false);
            if changed {
                refresh(hwnd);
            }
        }
        _ => {}
    }
}

fn handle_char(hwnd: HWND, code: u32) {
    let changed = with_app(|app| {
        if !app.ui.search_focus || app.ui.recorder.is_recording() {
            return false;
        }
        match char::from_u32(code) {
            Some('\u{8}') => {
                app.ui.search.pop();
                true
            }
            Some(c) if !c.is_control() && app.ui.search.chars().count() < 40 => {
                app.ui.search.push(c);
                true
            }
            _ => false,
        }
    })
    .unwrap_or(false);
    if changed {
        refresh(hwnd);
    }
}

fn apply_hotkey(hotkey: Hotkey) {
    with_app(|app| {
        app.session.set_hotkey(hotkey);
        app.ui.recorder.cancel();
    });
    save_settings();
    refresh_if_open();
}

/// Apply an action produced by the UI to the app state, then repaint.
fn apply(hwnd: HWND, action: Action) {
    match action {
        Action::None | Action::Navigate(_) | Action::BeginRecord | Action::ClearPreview => {}
        Action::SetMode(mode) => {
            super::select_mode(mode);
        }
        Action::SetDefaultLayout(layout) => {
            super::select_default_layout(layout);
        }
        Action::SetKeymapLayout(_) => {}
        Action::SetDelay(ms) => {
            let changed = with_app(|app| {
                let ms = ms.clamp(
                    crate::settings::MIN_COMMIT_DELAY_MS,
                    crate::settings::MAX_COMMIT_DELAY_MS,
                );
                let changed = app.settings.commit_delay_ms != ms;
                app.settings.commit_delay_ms = ms;
                changed
            })
            .unwrap_or(false);
            if changed {
                super::sync_commit_timer();
                save_settings();
            }
        }
        Action::CancelRecord => {
            with_app(|app| app.ui.recorder.cancel());
        }
        Action::ResetHotkey => {
            apply_hotkey(Hotkey::default());
        }
        Action::ToggleNotify => {
            with_app(|app| app.settings.notify_on_switch = !app.settings.notify_on_switch);
            save_settings();
        }
        Action::ToggleClickCommit => {
            with_app(|app| app.settings.commit_on_click = !app.settings.commit_on_click);
            save_settings();
        }
        Action::ToggleStartup => {
            let wanted = with_app(|app| !app.settings.start_with_windows).unwrap_or(false);
            match super::startup::set_enabled(wanted) {
                Ok(()) => {
                    with_app(|app| {
                        app.settings.start_with_windows = wanted;
                        app.ui.startup_error = None;
                    });
                    save_settings();
                }
                Err(message) => {
                    with_app(|app| app.ui.startup_error = Some(message));
                }
            }
        }
        Action::OpenFolder => open_settings_folder(),
        Action::OpenSettingsFile => open_settings_file(),
    }
    refresh(hwnd);
}

fn open_settings_folder() {
    let Some(path) = with_app(|app| app.settings_path.clone()).flatten() else {
        return;
    };
    let folder = path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| path.clone());
    let _ = std::fs::create_dir_all(&folder);
    let verb = wide("explore");
    let target = wide(&folder.display().to_string());
    unsafe {
        ShellExecuteW(
            None,
            pcwstr(&verb),
            pcwstr(&target),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

fn open_settings_file() {
    let Some(path) = with_app(|app| app.settings_path.clone()).flatten() else {
        return;
    };
    // Make sure the file exists so Notepad opens something useful.
    if !path.exists() {
        save_settings();
    }
    let verb = wide("open");
    let target = wide(&path.display().to_string());
    unsafe {
        ShellExecuteW(
            None,
            pcwstr(&verb),
            pcwstr(&target),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

