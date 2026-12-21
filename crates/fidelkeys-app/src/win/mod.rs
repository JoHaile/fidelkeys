//! Windows shell: one hidden top-level window, one tray icon, one keyboard
//! hook, all on the main thread and driven by a single message loop.
//!
//! Because the hook callback, the window procedure and the message loop run
//! on the same thread, the app state needs no locks. Every Win32 call that
//! can re-enter this thread (injecting text, showing the tray menu, touching
//! the tray icon) is made *outside* any borrow of the state (see [`with_app`]).

pub mod hook;
pub mod icon;
pub mod inject;
pub mod panel;
pub mod startup;
pub mod tray;

use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};
use std::path::PathBuf;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, HWND, HINSTANCE, ERROR_ALREADY_EXISTS,
};
use windows::Win32::Graphics::Gdi::HBRUSH;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW, KillTimer,
    LoadCursorW, MessageBoxW, PostMessageW, RegisterClassExW, RegisterWindowMessageW, SetTimer,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, UnregisterClassW, HICON, MSG,
    WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSEXW, WNDCLASS_STYLES, IDC_ARROW, MB_ICONERROR,
    MB_ICONINFORMATION, MB_OK, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP,
};

use crate::policy;
use crate::session::{Layout, Mode, Session};
use crate::settings::{self, Settings};
use crate::trayclick;
use crate::ui;

/// Value put in `KEYBDINPUT.dwExtraInfo` for every event FidelKeys injects.
/// The hook ignores events carrying it, so we never translate our own output.
/// Spells "FKEY" in ASCII; fits in 32 bits for a 32-bit build as well.
pub const FIDELKEYS_MAGIC: usize = 0x464B_4559;

/// `NOTIFYICONDATAW.uCallbackMessage`: the tray sends this to our window.
pub const WM_TRAYICON: u32 = WM_APP + 1;
/// Posted by the hook when the hotkey changed the mode; the window then
/// refreshes the tray icon and saves settings, off the hook's critical path.
pub const WM_APP_MODE_CHANGED: u32 = WM_APP + 2;
/// Posted to the hidden window to shut the whole app down cleanly.
pub const WM_APP_QUIT: u32 = WM_APP + 3;

pub const TRAY_ICON_ID: u32 = 1;
pub const WINDOW_CLASS: &str = "FidelKeys.HiddenWindow";
pub const WINDOW_TITLE: &str = "FidelKeys";

/// `SetTimer` id of the idle commit timer on the hidden window.
pub const COMMIT_TIMER_ID: usize = 1;
// The idle commit delay itself lives in `settings`: 500 ms by default, and
// adjustable from the control panel (see `Settings::commit_delay`).

/// `text` as a NUL-terminated UTF-16 buffer for the `...W` Win32 functions.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Borrow a `PCWSTR` pointing at a buffer made by [`wide`].
///
/// Safety: `buffer` must stay alive for as long as the returned pointer is
/// used (in practice: until the Win32 call returns).
pub fn pcwstr(buffer: &[u16]) -> PCWSTR {
    PCWSTR::from_raw(buffer.as_ptr())
}

/// Everything the running app owns. Lives in a thread-local so the hook
/// procedure and the window procedure (both on the main thread) can reach it.
pub struct App {
    pub session: Session,
    /// Every persisted preference (the session fields are kept in step by
    /// [`save_settings`]).
    pub settings: Settings,
    pub settings_path: Option<PathBuf>,
    pub hwnd: HWND,
    pub icons: icon::Icons,
    pub tray: tray::NotifyIcon,
    /// Which keys are swallowed, and whether the hotkey key is held down
    /// (auto-repeat must swallow repeats without toggling again).
    pub hook: policy::KeyTracker,
    /// Folds the tray's notifications so one physical click toggles once.
    pub tray_click: trayclick::ClickGate,
    /// Control panel state (page, preview box, recorder, search...).
    pub ui: ui::Ui,
}

thread_local! {
    static APP: RefCell<Option<App>> = RefCell::new(None);
    static TASKBAR_CREATED: Cell<u32> = Cell::new(0);
}

/// Run `f` with a short-lived borrow of the app state.
///
/// Never call Win32 functions that can re-enter this thread inside `f`
/// (injecting input, menus, tray calls, window destruction): compute what
/// you need, drop the borrow, then make the call.
pub fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| cell.borrow_mut().as_mut().map(f))
}

fn taskbar_created_message() -> u32 {
    TASKBAR_CREATED.with(|cell| cell.get())
}

// ---------------------------------------------------------------------------
// Mode changes (tray)
// ---------------------------------------------------------------------------

/// Send text to whichever window has focus, unless that window is our own
/// control panel (switching modes from the panel must never type into it).
fn inject_to_focused(text: &str) {
    if text.is_empty() {
        return;
    }
    let panel = with_app(|app| app.ui.hwnd).unwrap_or_default();
    let foreground = unsafe { GetForegroundWindow() };
    if !panel.0.is_null() && foreground == panel {
        return;
    }
    inject::send_text(text);
}

/// Shared tail of every mode change: inject flushed text, keep the idle
/// timer, tray icon, settings file and open panel in step with the session.
fn finish_mode_change(flushed: Option<String>) {
    let Some(flushed) = flushed else {
        return;
    };
    inject_to_focused(&flushed);
    sync_commit_timer();
    refresh_tray();
    save_settings();
    panel::refresh_if_open();
}

/// Switch directly to a mode chosen in the tray menu or the control panel.
/// Pending text is flushed in the layout that was active before the switch.
pub fn select_mode(mode: Mode) {
    finish_mode_change(with_app(|app| app.session.set_mode(mode)));
}

/// Choose which Amharic layout the toggle hotkey returns to.
pub fn select_default_layout(layout: Layout) {
    finish_mode_change(with_app(|app| app.session.set_last_amharic(layout)));
}

/// Left-click on the tray icon: step through every mode in turn,
/// English -> Phonetic (SERA) -> Power Ge'ez -> English.
pub fn cycle_from_tray() {
    finish_mode_change(with_app(|app| app.session.cycle()));
}

/// Tray menu "Switch English / Amharic": the same English <-> last Amharic
/// toggle as the global hotkey.
pub fn toggle_from_tray() {
    finish_mode_change(with_app(|app| app.session.toggle()));
}

/// Update the tray icon and tooltip to match the active mode.
pub fn refresh_tray() {
    let info = with_app(|app| {
        let mode = app.session.mode();
        (
            app.tray,
            app.icons.for_mode(mode),
            format!("FidelKeys - {}", mode.display_name()),
        )
    });
    if let Some((tray, icon, tip)) = info {
        tray.update(icon, &tip);
    }
}

/// Persist the current mode, remembered Amharic layout, hotkey and every
/// control-panel preference.
pub fn save_settings() {
    let data = with_app(|app| {
        let path = app.settings_path.clone()?;
        app.settings.apply_session(
            app.session.mode(),
            app.session.last_amharic(),
            app.session.hotkey(),
        );
        let settings = app.settings.clone();
        Some((path, settings))
    })
    .flatten();
    if let Some((path, settings)) = data {
        let _ = settings::save(&path, &settings);
    }
}

/// Stop FidelKeys: close the panel, then ask the hidden window to close,
/// which ends the message loop and runs the normal shutdown.
pub fn quit_app() {
    panel::destroy();
    if let Some(hwnd) = with_app(|app| app.hwnd) {
        unsafe {
            let _ = PostMessageW(hwnd, WM_APP_QUIT, windows::Win32::Foundation::WPARAM(0), windows::Win32::Foundation::LPARAM(0));
        }
    }
}

// ---------------------------------------------------------------------------
// Committing buffered keys
// ---------------------------------------------------------------------------
//
// A bare consonant stays in the engine until the next key proves what it was
// (`q` alone is ቅ, `qa` is ቃ). That is invisible while typing, but if the user
// simply stops, the letter must still appear: the idle timer commits it. The
// mouse hook commits it as well, *before* a click moves the caret or switches
// to another window.

/// Commit whatever is buffered right now and stop the idle timer.
pub fn commit_pending() {
    stop_commit_timer();
    let flushed = with_app(|app| app.session.flush());
    if let Some(text) = flushed {
        inject::send_text(&text);
    }
}

/// Start the idle timer while keys are buffered, stop it when the buffer is
/// empty. Every call restarts the countdown, so it only fires once the user
/// has really stopped typing.
pub fn sync_commit_timer() {
    let Some((hwnd, pending, delay)) = with_app(|app| {
        (
            app.hwnd,
            !app.session.pending().is_empty(),
            app.settings.commit_delay(),
        )
    }) else {
        return;
    };
    unsafe {
        if pending {
            SetTimer(hwnd, COMMIT_TIMER_ID, delay, None);
        } else {
            let _ = KillTimer(hwnd, COMMIT_TIMER_ID);
        }
    }
}

fn stop_commit_timer() {
    if let Some(hwnd) = with_app(|app| app.hwnd) {
        unsafe {
            let _ = KillTimer(hwnd, COMMIT_TIMER_ID);
        }
    }
}

// ---------------------------------------------------------------------------
// Hidden window + message loop
// ---------------------------------------------------------------------------

/// Register the hidden window class and create the (never shown) window.
pub fn create_window(hinstance: HINSTANCE) -> Result<HWND, String> {
    let class_name = wide(WINDOW_CLASS);
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: WNDCLASS_STYLES(0),
        lpfnWndProc: Some(tray::wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: HICON::default(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
        hbrBackground: HBRUSH::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: pcwstr(&class_name),
        hIconSm: HICON::default(),
    };
    let atom = unsafe { RegisterClassExW(&wc) };
    if atom == 0 {
        return Err(format!(
            "Could not register the FidelKeys window class (Windows error {}).",
            unsafe { GetLastError().0 }
        ));
    }
    let title = wide(WINDOW_TITLE);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            pcwstr(&class_name),
            pcwstr(&title),
            WINDOW_STYLE(0), // hidden top-level window (no WS_VISIBLE)
            0,
            0,
            0,
            0,
            None,
            None,
            hinstance,
            None,
        )
    }
    .map_err(|e| {
        format!(
            "Could not create the FidelKeys window (Windows error 0x{:08X}).",
            e.code().0
        )
    })
}

/// Destroy the hidden window and unregister its class.
pub fn destroy_window(hwnd: HWND, hinstance: HINSTANCE) {
    unsafe {
        let _ = DestroyWindow(hwnd);
        let class_name = wide(WINDOW_CLASS);
        let _ = UnregisterClassW(pcwstr(&class_name), hinstance);
    }
}

pub(crate) fn show_error(message: &str) {
    let text = wide(message);
    let caption = wide(WINDOW_TITLE);
    unsafe {
        let _ = MessageBoxW(
            None,
            pcwstr(&text),
            pcwstr(&caption),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn show_info(message: &str) {
    let text = wide(message);
    let caption = wide(WINDOW_TITLE);
    unsafe {
        let _ = MessageBoxW(
            None,
            pcwstr(&text),
            pcwstr(&caption),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Entry point called from `main`.
pub fn run() {
    if let Err(message) = run_inner() {
        show_error(&message);
    }
}

fn run_inner() -> Result<(), String> {
    // Per-monitor DPI awareness: crisp tray icon and control panel at any
    // display scaling, and the panel rescales when moved to another monitor.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    // One FidelKeys per logon session. The mutex is held until we return.
    let mutex_name = wide("Local\\FidelKeys.SingleInstance");
    let mutex = match unsafe { CreateMutexW(None, false, pcwstr(&mutex_name)) } {
        Ok(handle) => {
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                show_info(
                    "FidelKeys is already running.\nLook for its icon in the notification area (system tray).",
                );
                let _ = unsafe { CloseHandle(handle) };
                return Ok(());
            }
            Some(handle)
        }
        // Without the guard the app still works; just don't block startup.
        Err(_) => None,
    };

    let result = start_and_pump();
    if let Some(handle) = mutex {
        let _ = unsafe { CloseHandle(handle) };
    }
    result
}

fn start_and_pump() -> Result<(), String> {
    let hmodule = unsafe { GetModuleHandleW(None) }
        .map_err(|e| format!("Could not get the program handle (Windows error 0x{:08X}).", e.code().0))?;
    let hinstance: HINSTANCE = hmodule.into();

    // Settings: missing or invalid values fall back to their defaults.
    let settings_path = settings::default_path();
    let settings = settings_path
        .as_deref()
        .map(settings::load)
        .unwrap_or_default();
    let session = Session::new(settings.mode, settings.last_amharic, settings.hotkey);

    // Hidden top-level window: receives the tray callback, menu commands,
    // posted mode changes and the TaskbarCreated broadcast.
    let hwnd = create_window(hinstance)?;

    let icons = match icon::Icons::create_all() {
        Ok(icons) => icons,
        Err(message) => {
            destroy_window(hwnd, hinstance);
            return Err(message);
        }
    };

    let taskbar_text = wide("TaskbarCreated");
    let taskbar_created = unsafe { RegisterWindowMessageW(pcwstr(&taskbar_text)) };
    TASKBAR_CREATED.with(|cell| cell.set(taskbar_created));

    let notify = tray::NotifyIcon::new(hwnd, TRAY_ICON_ID, WM_TRAYICON);
    let start_icon = icons.for_mode(session.mode());
    let start_tip = format!("FidelKeys - {}", session.mode().display_name());
    notify.add(start_icon, &start_tip);

    APP.with(|cell| {
        *cell.borrow_mut() = Some(App {
            session,
            settings,
            settings_path,
            hwnd,
            icons,
            tray: notify,
            hook: policy::KeyTracker::default(),
            tray_click: trayclick::ClickGate::new(),
            ui: ui::Ui::new(),
        });
    });

    // Low-level hooks are delivered to the thread that installed them and
    // pumps messages, so the hooks and the window must share this thread.
    let hook = match unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook::keyboard_proc),
            hinstance,
            0,
        )
    } {
        Ok(hook) => hook,
        Err(e) => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().take() {
                    app.tray.remove();
                    app.icons.destroy();
                }
            });
            destroy_window(hwnd, hinstance);
            return Err(format!(
                "Could not install the keyboard hook (Windows error 0x{:08X}).",
                e.code().0
            ));
        }
    };

    // The mouse hook only commits buffered text before a click can move the
    // caret or switch windows. Without it the idle timer still commits that
    // text, so a failure here is not fatal.
    let mouse_hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(hook::mouse_proc), hinstance, 0) }
        .ok();

    // The one message loop. Tray clicks, menu commands, posted mode changes
    // and every low-level hook callback are handled while we sit in here.
    let mut msg: MSG = unsafe { zeroed() };
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    // Shutdown: remove every trace of the app from the system.
    panel::destroy();
    if let Some(mouse_hook) = mouse_hook {
        unsafe {
            let _ = UnhookWindowsHookEx(mouse_hook);
        }
    }
    unsafe {
        let _ = UnhookWindowsHookEx(hook);
    }
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().take() {
            app.tray.remove();
            app.icons.destroy();
        }
    });
    destroy_window(hwnd, hinstance);
    Ok(())
}
