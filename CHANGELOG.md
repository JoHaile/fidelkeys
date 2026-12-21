# Changelog

All notable changes to FidelKeys are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-22

The first public release of FidelKeys.

### Added

- Native Windows 10/11 tray app that types Amharic (Ethiopic Unicode) on a
  normal US QWERTY keyboard in any application.
- Two Amharic layouts: **Phonetic (SERA)** (932 rules, derived from GFF
  Amharic 3.3) and **Power Ge'ez** (438 rules, derived from SIL Ethiopic
  Power-G 1.2.6). Fresh installs start in Phonetic (SERA).
- Silent prefix-buffering engine: a consonant waits until the next key
  settles its vowel; provisional characters are never shown and Backspace is
  never sent to the document. Space/Enter/Tab commit and pass through,
  Backspace edits pending keys, Escape cancels, Shift works mid-word, Caps
  Lock is ignored in Amharic modes, and Ctrl/Alt/Win shortcuts flush pending
  text and pass through.
- Pause commit (default 500 ms, adjustable 200–1000 ms) and click-to-commit
  so a lone consonant always appears where the caret was.
- Global toggle hotkey (`Ctrl+Shift+Space` by default, recordable in the
  panel) switching English ↔ last Amharic layout.
- Tray left-click cycling all three modes: English → Phonetic (SERA) →
  Power Ge'ez → English, with a click gate so duplicate or double-click
  notifications count once.
- Tray right-click menu: Settings…, English, Phonetic (SERA), Power Ge'ez,
  Switch, Exit; mode-coloured supersampled tray icons and tooltips.
- Native control panel with five pages (General, Layouts, Hotkey, Behavior,
  About), Direct2D/DirectWrite rendering, dark Windows 11 title bar and
  rounded corners, sliding animations that honour "Show animations",
  minimize-to-tray with ✕ to quit, Try-it preview for both layouts, key-map
  browser and search, hotkey recorder with warnings, and Start with Windows.
- Plain-text `%APPDATA%\FidelKeys\settings.txt` with validation on load and
  safe defaults for every key.
- Privacy-by-design build: no network calls, no telemetry, no typing logs;
  no networking DLLs or APIs in the release executable.
- Single-file portable release (`dist\FidelKeys.exe`) with embedded app icon
  and Windows version resource, SHA256 checksum, one-command release build
  script, GitHub Actions CI and tag-driven Releases.
- MIT License, third-party notices, README with screenshots, manual test
  checklist and contributor guide.

### Known limitations

- No installer and no code signing yet; SmartScreen may warn on first run.
- Elevated windows require running FidelKeys elevated as well (Windows UIPI).
- Some UWP/Store apps and games using DirectInput/raw input ignore injected
  Unicode.
- Input assumes US QWERTY key positions; password fields are treated like any
  other text box.
- Custom profiles, per-app preferences and the optional TSF composition spike
  are planned for later releases.

[0.1.0]: https://github.com/JoHaile/fidelkeys/releases/tag/v0.1.0
