//! FidelKeys: type Amharic (Ethiopic Unicode) on a normal US QWERTY keyboard
//! in any Windows 10/11 application.
//!
//! The crate is split into pure modules that can be unit-tested anywhere
//! (`hotkey`, `keymap`, `session`, `settings`) and the Windows shell in
//! `win` (keyboard hook, text injection, tray icon, hidden window).
//! FidelKeys never opens a network connection and never records what you type.

// A release build is a tray app with no console window. Debug builds keep
// the console so `cargo run` can show messages.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod hotkey;
pub mod keymap;
pub mod policy;
pub mod session;
pub mod settings;
pub mod trayclick;

#[cfg(windows)]
pub mod ui;

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("FidelKeys is a Windows 10/11 application.");
}
