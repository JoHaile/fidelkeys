//! Persisted settings: a tiny, human-editable `key=value` text file.
//!
//! Nothing about what the user typed is ever stored: only the active mode, the
//! last Amharic layout, the hotkey, and the handful of control-panel
//! preferences listed below. Every value is validated on load; anything
//! invalid falls back to its default so a bad edit can never stop FidelKeys
//! from starting.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::hotkey::Hotkey;
use crate::session::{Layout, Mode};

/// How long buffered keys may wait for the next key before they are committed.
pub const DEFAULT_COMMIT_DELAY_MS: u32 = 500;
pub const MIN_COMMIT_DELAY_MS: u32 = 200;
pub const MAX_COMMIT_DELAY_MS: u32 = 1000;

/// Control-panel window size, in logical pixels at 96 dpi.
pub const DEFAULT_PANEL_SIZE: (i32, i32) = (860, 660);
pub const MIN_PANEL_WIDTH: i32 = 640;
pub const MAX_PANEL_WIDTH: i32 = 1600;
pub const MIN_PANEL_HEIGHT: i32 = 460;
pub const MAX_PANEL_HEIGHT: i32 = 1200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    pub last_amharic: Layout,
    pub hotkey: Hotkey,
    /// Idle delay before buffered keys are committed (200–1000 ms).
    pub commit_delay_ms: u32,
    /// Commit buffered text when a mouse button goes down.
    pub commit_on_click: bool,
    /// Show a tray notification when the layout changes.
    pub notify_on_switch: bool,
    /// Start FidelKeys when the user signs in (HKCU Run key).
    pub start_with_windows: bool,
    /// Size of the control panel window.
    pub panel_size: (i32, i32),
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Sera,
            last_amharic: Layout::Sera,
            hotkey: Hotkey::default(),
            commit_delay_ms: DEFAULT_COMMIT_DELAY_MS,
            commit_on_click: true,
            notify_on_switch: true,
            start_with_windows: false,
            panel_size: DEFAULT_PANEL_SIZE,
        }
    }
}

impl Settings {
    /// Keep the three session fields in step with the running session.
    pub fn apply_session(&mut self, mode: Mode, last_amharic: Layout, hotkey: Hotkey) {
        self.mode = mode;
        self.last_amharic = last_amharic;
        self.hotkey = hotkey;
    }

    /// The commit delay actually used by the app, clamped to a sane range.
    pub fn commit_delay(&self) -> u32 {
        self.commit_delay_ms
            .clamp(MIN_COMMIT_DELAY_MS, MAX_COMMIT_DELAY_MS)
    }
}

fn clamp_panel_size(width: i32, height: i32) -> (i32, i32) {
    (
        width.clamp(MIN_PANEL_WIDTH, MAX_PANEL_WIDTH),
        height.clamp(MIN_PANEL_HEIGHT, MAX_PANEL_HEIGHT),
    )
}

/// Accept `on`/`off` as well as the usual spellings.
fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Some(true),
        "off" | "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

/// Parse settings text leniently: unknown keys are ignored, invalid values
/// fall back to their defaults, and `#`/`;` start comments.
pub fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        match key.as_str() {
            "mode" => {
                if let Some(mode) = Mode::parse(value) {
                    settings.mode = mode;
                }
            }
            "last_amharic" => {
                if let Some(layout) = Layout::parse(value) {
                    settings.last_amharic = layout;
                }
            }
            "hotkey" => {
                if let Ok(hotkey) = Hotkey::parse(value) {
                    settings.hotkey = hotkey;
                }
            }
            "commit_delay_ms" => {
                if let Ok(ms) = value.parse::<u32>() {
                    settings.commit_delay_ms =
                        ms.clamp(MIN_COMMIT_DELAY_MS, MAX_COMMIT_DELAY_MS);
                }
            }
            "commit_on_click" => {
                if let Some(on) = parse_bool(value) {
                    settings.commit_on_click = on;
                }
            }
            "notify_on_switch" => {
                if let Some(on) = parse_bool(value) {
                    settings.notify_on_switch = on;
                }
            }
            "start_with_windows" => {
                if let Some(on) = parse_bool(value) {
                    settings.start_with_windows = on;
                }
            }
            "panel_size" => {
                let parts: Vec<&str> = value.split(['x', 'X', ',']).map(str::trim).collect();
                if parts.len() == 2 {
                    if let (Ok(w), Ok(h)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
                        settings.panel_size = clamp_panel_size(w, h);
                    }
                }
            }
            _ => {}
        }
    }
    // Keep the two mode fields consistent: an active Amharic mode is also
    // the last Amharic layout, so the toggle always returns to it.
    if let Some(layout) = settings.mode.layout() {
        settings.last_amharic = layout;
    }
    settings
}

/// Render settings to the text format written to disk.
pub fn render(settings: &Settings) -> String {
    let on_off = |value: bool| if value { "on" } else { "off" };
    let mut out = String::new();
    out.push_str("# FidelKeys settings. Safe to edit while FidelKeys is closed.\n");
    out.push_str("# mode: english | sera (Phonetic) | power (Power Ge'ez)\n");
    out.push_str(&format!("mode={}\n", settings.mode.as_str()));
    out.push_str("# last_amharic: sera | power\n");
    out.push_str(&format!("last_amharic={}\n", settings.last_amharic.as_str()));
    out.push_str("# hotkey: ctrl/alt/shift/win plus a key, e.g. ctrl+shift+space\n");
    out.push_str(&format!("hotkey={}\n", settings.hotkey.to_config_string()));
    out.push_str("# commit_delay_ms: 200-1000, how long a pending syllable waits\n");
    out.push_str(&format!("commit_delay_ms={}\n", settings.commit_delay()));
    out.push_str("# commit_on_click: on | off\n");
    out.push_str(&format!(
        "commit_on_click={}\n",
        on_off(settings.commit_on_click)
    ));
    out.push_str("# notify_on_switch: on | off\n");
    out.push_str(&format!(
        "notify_on_switch={}\n",
        on_off(settings.notify_on_switch)
    ));
    out.push_str("# start_with_windows: on | off\n");
    out.push_str(&format!(
        "start_with_windows={}\n",
        on_off(settings.start_with_windows)
    ));
    out.push_str("# panel_size: width x height of the control panel\n");
    out.push_str(&format!(
        "panel_size={}x{}\n",
        settings.panel_size.0, settings.panel_size.1
    ));
    out
}

/// `%APPDATA%\FidelKeys\settings.txt` (or `None` if `APPDATA` is unset).
pub fn default_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| {
        PathBuf::from(dir)
            .join("FidelKeys")
            .join("settings.txt")
    })
}

/// Load settings from `path`. A missing or unreadable file gives defaults.
pub fn load(path: &Path) -> Settings {
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(_) => Settings::default(),
    }
}

/// Save settings to `path`, creating the folder if needed. The write goes to
/// a temporary file first so a crash mid-write cannot leave a truncated file.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = render(settings);
    let tmp = path.with_extension("txt.tmp");
    fs::write(&tmp, text.as_bytes())?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Some antivirus / sync tools briefly lock the target; fall back
            // to a direct write.
            let _ = fs::remove_file(&tmp);
            fs::write(path, text.as_bytes())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_frozen_spec() {
        let d = Settings::default();
        assert_eq!(d.mode, Mode::Sera);
        assert_eq!(d.last_amharic, Layout::Sera);
        assert_eq!(d.hotkey, Hotkey::default());
        assert_eq!(d.commit_delay_ms, DEFAULT_COMMIT_DELAY_MS);
        assert!(d.commit_on_click);
        assert!(d.notify_on_switch);
        assert!(!d.start_with_windows);
        assert_eq!(d.panel_size, DEFAULT_PANEL_SIZE);
    }

    #[test]
    fn render_then_parse_round_trips() {
        let settings = Settings {
            mode: Mode::English,
            last_amharic: Layout::Power,
            hotkey: Hotkey::parse("ctrl+alt+a").unwrap(),
            commit_delay_ms: 350,
            commit_on_click: false,
            notify_on_switch: false,
            start_with_windows: true,
            panel_size: (900, 700),
        };
        let text = render(&settings);
        assert_eq!(parse(&text), settings);
        assert!(text.contains("mode=english"));
        assert!(text.contains("last_amharic=power"));
        assert!(text.contains("hotkey=ctrl+alt+a"));
        assert!(text.contains("commit_delay_ms=350"));
        assert!(text.contains("panel_size=900x700"));
    }

    #[test]
    fn invalid_values_fall_back_to_defaults() {
        let text = "\
mode=banana
last_amharic=pluto
hotkey=a
commit_delay_ms=soon
commit_on_click=perhaps
notify_on_switch=maybe
start_with_windows=maybe
panel_size=big
nonsense line without equals
";
        assert_eq!(parse(text), Settings::default());
    }

    #[test]
    fn invalid_hotkey_keeps_default_but_other_keys_still_apply() {
        let text = "mode=power\nhotkey=shift+a\n";
        let parsed = parse(text);
        assert_eq!(parsed.mode, Mode::Power);
        assert_eq!(parsed.last_amharic, Layout::Power); // follows the active mode
        assert_eq!(parsed.hotkey, Hotkey::default());
    }

    #[test]
    fn active_amharic_mode_overrides_a_stale_last_amharic() {
        let parsed = parse("mode=power\nlast_amharic=sera\n");
        assert_eq!(parsed.mode, Mode::Power);
        assert_eq!(parsed.last_amharic, Layout::Power);

        // In English mode the remembered Amharic layout is kept as written.
        let parsed = parse("mode=english\nlast_amharic=power\n");
        assert_eq!(parsed.mode, Mode::English);
        assert_eq!(parsed.last_amharic, Layout::Power);
    }

    #[test]
    fn comments_blank_lines_and_extra_spaces_are_fine() {
        let text = "\
# comment
; another comment

  mode = power
hotkey = Ctrl + Alt + A
";
        let parsed = parse(text);
        assert_eq!(parsed.mode, Mode::Power);
        assert_eq!(parsed.hotkey, Hotkey::parse("ctrl+alt+a").unwrap());
    }

    #[test]
    fn numeric_ranges_are_clamped_not_rejected() {
        let parsed = parse("commit_delay_ms=5\npanel_size=100x4000\n");
        assert_eq!(parsed.commit_delay_ms, MIN_COMMIT_DELAY_MS);
        assert_eq!(parsed.panel_size.0, MIN_PANEL_WIDTH);
        assert_eq!(parsed.panel_size.1, MAX_PANEL_HEIGHT);

        let parsed = parse("commit_delay_ms=99999\npanel_size=4000x10\n");
        assert_eq!(parsed.commit_delay_ms, MAX_COMMIT_DELAY_MS);
        assert_eq!(parsed.panel_size.0, MAX_PANEL_WIDTH);
        assert_eq!(parsed.panel_size.1, MIN_PANEL_HEIGHT);
    }

    #[test]
    fn panel_size_accepts_a_comma_separator() {
        assert_eq!(parse("panel_size=880, 620\n").panel_size, (880, 620));
    }

    #[test]
    fn booleans_accept_the_common_spellings() {
        assert!(parse("notify_on_switch=yes\n").notify_on_switch);
        assert!(!parse("notify_on_switch=0\n").notify_on_switch);
        assert!(parse("commit_on_click=TRUE\n").commit_on_click);
        assert!(!parse("commit_on_click=Off\n").commit_on_click);
    }

    #[test]
    fn save_then_load_uses_a_real_file_and_missing_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!(
            "fidelkeys-settings-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("settings.txt");

        // Missing file -> defaults, no error.
        assert_eq!(load(&path), Settings::default());

        let settings = Settings {
            mode: Mode::Power,
            last_amharic: Layout::Power,
            hotkey: Hotkey::parse("win+f12").unwrap(),
            commit_delay_ms: 800,
            commit_on_click: false,
            notify_on_switch: true,
            start_with_windows: true,
            panel_size: (1000, 800),
        };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), settings);

        // Saving again overwrites cleanly.
        let other = Settings::default();
        save(&path, &other).unwrap();
        assert_eq!(load(&path), other);
        assert!(!path.with_extension("txt.tmp").exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
