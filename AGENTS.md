# FidelKeys — working contract for agents

FidelKeys is a small native Rust tray app for Windows 10/11 that lets people
type Amharic (Ethiopic Unicode) on a normal US QWERTY keyboard, in any app.
It is a transliteration layer, not translation: keystrokes in, Ethiopic text
out. The owner is new to Rust, so explain Cargo commands in plain language and
build in small steps that compile and run.

## Non-negotiables

- **No network calls, ever.** No telemetry, no update checks, no crash
  reporting. The release build must not contain networking code.
- **Never log or store typed text.** Settings hold only: active mode, last
  Amharic layout, hotkey, and the control-panel preferences (`commit_delay_ms`,
  `commit_on_click`, `notify_on_switch`, `start_with_windows`, `panel_size`).
  The only thing outside `settings.txt` is the HKCU Run entry for
  `start_with_windows`, written only when the user turns that switch on.
- **No third-party dependency in `keyboard-core`.** The app crate may use the
  `windows` crate and nothing else (ask the owner before adding any other).
- **Mappings are frozen in `docs/layout-spec.md`.** Do not change a mapping
  without updating the generator, the TSV profiles, the golden corpus and the
  spec together.
- Keep the binary small, startup instant, and idle CPU effectively zero.
  Report the release binary size when you build one.
- Be honest about what could not be verified on real Windows.

## Layout of the repository

| Path | What it is |
|---|---|
| `docs/layout-spec.md` | Frozen conventions, modes, settings, limitations |
| `docs/layout-research.md` | Why the layouts are what they are; provenance |
| `crates/keyboard-core` | Pure, OS-independent typing engine (table-driven prefix engine) |
| `crates/keyboard-core/profiles/*.tsv` | Generated mapping tables (`sera_phonetic`, `power_geez`) |
| `crates/keyboard-core/tests/corpus.rs` | Golden corpus: every mapping change goes through it |
| `crates/fidelkeys-cli` | Tiny CLI demo of the engine |
| `crates/fidelkeys-app` | Windows tray app: keyboard hook, `SendInput`, tray icon, control panel, settings |
| `crates/fidelkeys-app/src/ui/` | Control-panel UI: state, layout painting (GDI), pages, preview and recorder logic |
| `crates/fidelkeys-app/src/win/panel.rs` | Control-panel window: DWM dark title bar, input routing, actions |
| `tools/derive-profiles.mjs` | Regenerates the TSV profiles from the upstream `.kmn` sources |
| `research/` | Read-only upstream snapshots (GFF Amharic, SIL Power-G; both MIT) |

Regenerate profiles with `node tools/derive-profiles.mjs`; run all tests with
`cargo test --workspace`.

## Architecture

1. **Engine** (`keyboard-core`): a profile is `keys<TAB>output` rules; the
   engine silently buffers the shortest ambiguous prefix and commits text as
   soon as it is certain. Never emits provisional characters, never asks the
   frontend to press Backspace in the document.
2. **Session** (`fidelkeys-app/src/session.rs`): pure state machine — active
   mode (`english`, `sera`, `power`), last Amharic layout, engine, flush on
   mode change. Fully unit-testable.
3. **Key policy** (`fidelkeys-app/src/policy.rs`): pure decision table for the
   keyboard hook (hotkey, modifiers, swallowed key-down/key-up pairing).
   `win/hook.rs` is only the thin Win32 shell around it.
4. **Windows shell**: single process, single thread with one message loop.
   `WH_KEYBOARD_LL` hook, a `WH_MOUSE_LL` hook that only commits buffered
   text on mouse button-down (never swallows), the hidden tray window and the
   control panel window (created lazily on first open) all live on the same
   thread, so state needs no locks. Injection uses `SendInput` with
   `KEYEVENTF_UNICODE` and `dwExtraInfo = FIDELKEYS_MAGIC`; the hooks ignore
   their own injections by that value. Hotkey is consumed only on fresh
   keydown (auto-repeat suppressed). The process is per-monitor DPI aware v2.
5. **Committing buffered keys** (`win/mod.rs`): the buffer is committed when
   the next key settles it, when a boundary/pass-through key arrives, on a
   mode change, on mouse button-down (`commit_pending`, before the click
   moves the caret, when `commit_on_click` is on), and after `commit_delay()`
   ms with no typing (`sync_commit_timer` / `SetTimer` on the hidden window
   handled as `WM_TIMER` in `win/tray.rs`; 500 ms default, 200–1000 ms
   adjustable). Without the pause commit a lone consonant such as `q` would
   stay invisible until the next key.
6. **Control panel** (`ui/mod.rs`, `ui/pages/*`, `win/panel.rs`): one native
   Win32 window, painted double-buffered with GDI, hit rectangles recorded
   during paint. `Ui` holds page, Try-it preview (two dedicated engines,
   separate from the session), hotkey recorder, search, focus and scroll
   state; `win/panel.rs` maps mouse/keyboard messages to `Ui` actions and
   applies them. `Ui::capture(panel_foreground)` tells the hook how to treat
   keys while the panel is focused (recorder passes everything, Try-it feeds
   the preview and swallows, search gets raw characters, elsewhere only the
   global hotkey applies). The ✕ button quits FidelKeys.
7. **Persistence** (`settings.rs`, `win/startup.rs`): `App.settings` is the
   full preference record; `save_settings` first copies mode/last_amharic/
   hotkey from the session, then writes the file atomically. Start with
   Windows mirrors an HKCU Run value and is only touched from the panel.

### Hook rules

- Toggle hotkey (default `Ctrl+Shift+Space`): flush pending text, switch
  English ↔ last Amharic layout, swallow the key.
- Mode `english`, or any Ctrl/Alt/Win modifier held (AltGr included): flush
  pending text (if any) and pass the key through.
- Translated keys (`Char`, Space, Enter, Tab, Backspace, Escape): feed the
  engine; swallow unless the engine says pass through. Space/Enter/Tab pass
  through after their flush text.
- Anything else (arrows, F-keys, Delete, numpad, mouse …): flush pending
  text and pass through. Pure modifier presses (Shift/Ctrl/Alt/Win alone)
  pass through without flushing, so shifted/modified letters (`s` then
  Shift+`a` → ሳ, `s` then Ctrl+`c`) resolve pending text at the letter key.
- Idle: `commit_delay_ms` after the last key with text still buffered, commit
  it (so a lone `q` → ቅ appears). Mouse button-down commits the buffer before
  the click reaches the application, so the text stays at the old caret; the
  mouse hook never swallows events. Both can be adjusted in the panel.
- **While the control panel is foreground**, `ui.capture()` decides:
  recorder → pass every key to the panel; Try-it box → feed the preview
  engines and swallow translated keys (never the real session); key-map search
  → pass raw characters; anywhere else → only the global hotkey is handled,
  all other keys pass through. FidelKeys never injects text into its own
  panel (flushed text is dropped); mode changes from the panel use
  `inject_to_focused`, which skips the panel.
- Caps Lock is ignored in Amharic modes (Shift alone decides case).
- Left-click tray icon cycles the mode (English → Phonetic (SERA) → Power
  Ge'ez → English); right-click opens the menu
  (Settings… / English / Phonetic (SERA) / Power Ge'ez / Switch / Exit).
  Icon colour and tooltip show the active mode. The panel's title-bar ✕
  quits FidelKeys; a one-time balloon explains that on first open.

### Settings

`%APPDATA%\FidelKeys\settings.txt`, plain `key=value` lines. Keys: `mode`,
`last_amharic`, `hotkey`, `commit_delay_ms` (200–1000, default 500),
`commit_on_click`, `notify_on_switch`, `start_with_windows` (booleans:
`on`/`off`/`true`/`false`/`yes`/`no`/`1`/`0`), `panel_size` (`WxH` or `W,H`,
clamped 640–1600 × 460–1200). Validate every value on load; anything invalid
falls back to its default and never blocks startup. See
`docs/layout-spec.md` §5 for the table and the HKCU Run key detail.

## Definition of done for v1

A tray app on Windows 10/11 that types Amharic into Notepad and a browser in
Phonetic (SERA) mode, keeps Power Ge'ez as the second Amharic mode, toggles
English/Amharic with a hotkey, persists its settings, passes `cargo test
--workspace`, and ships with an Inno Setup installer, a SHA256 checksum per
release, and a clear privacy statement. Out of scope for v1: suggestions,
personal dictionary, keyboard viewer, onboarding, per-app preferences, typing
stats, extra layouts.

## Later, not now

- Time-boxed TSF spike (real composition via Text Services Framework) — see
  `docs/tsf-spike.md` once written.
- Custom profiles, code signing, per-app preferences.
