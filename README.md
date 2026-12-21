<p align="center"><img src="assets/icon/fidelkeys_256.png" width="112" alt="FidelKeys icon"></p>
<h1 align="center">FidelKeys</h1>
<p align="center"><b>Type Amharic (Ethiopic) on any Windows keyboard.</b><br>
Native Rust · single portable <code>.exe</code> · ~330 KB · no network, no telemetry, no admin</p>

<p align="center">
  <a href="https://github.com/JoHaile/fidelkeys/releases/latest"><img src="https://img.shields.io/github/v/release/JoHaile/fidelkeys?color=2e7d32&amp;label=release" alt="Latest release"></a>
  <a href="https://github.com/JoHaile/fidelkeys/releases"><img src="https://img.shields.io/github/downloads/JoHaile/fidelkeys/total?color=2e7d32" alt="Downloads"></a>
  <a href="https://github.com/JoHaile/fidelkeys/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/JoHaile/fidelkeys/ci.yml?branch=main&amp;label=build" alt="Build status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/JoHaile/fidelkeys?color=blue" alt="MIT License"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&amp;logoColor=white" alt="Windows 10 | 11"></a>
  <img src="https://img.shields.io/badge/rust-stable-dea584?logo=rust&amp;logoColor=white" alt="Rust">
</p>

<p align="center">
  <img src="assets/screenshots/panel-general.png" width="820" alt="FidelKeys control panel — General page">
</p>

FidelKeys is a small native tray app for Windows 10 and 11 that lets you type
Amharic (Ethiopic Unicode) on a normal US QWERTY keyboard, in **any**
application. It sits quietly in the notification area, turns keystrokes into
Ethiopic text, and types that text into whichever window has focus. It
transliterates — it does not translate.

> **Privacy by design:** no network calls, no telemetry, no update checks, no
> typing history. The release binary contains no networking code. The only
> thing FidelKeys stores is your own settings file.

## Why FidelKeys?

- **Two real Amharic layouts.** *Phonetic (SERA)* for everyday typing the way
  words sound (`selam ` → ሰላም, `sA ` → ሳ, `amarNa ` → አማርኛ), and *Power Ge'ez*
  for the original one-key-per-order layout (`slame ` → ሰላም, `xmareNa ` → አማርኛ).
- **Silent, clever buffering.** FidelKeys holds an ambiguous consonant until
  the next key settles its vowel. It never shows provisional characters and
  never asks the app to press Backspace in your document.
- **Works everywhere you type.** Notepad, browsers, chat apps, IDEs, search
  boxes — anything that accepts normal keyboard input.
- **Tiny and instant.** A single native Rust executable of about 330 KB, no
  installer required, no background services, and effectively 0% idle CPU.
- **A control panel that respects your desktop.** Native Direct2D/DirectWrite
  rendering, a dark Windows 11 title bar and rounded corners, crisp at any
  DPI, with smooth motion that honours Windows' "Show animations" setting.
- **Open source under MIT.** The typing engine is OS-independent and fully
  unit-tested; the layouts come from MIT-licensed upstream keyboard projects.

## Install

### Download the portable executable

1. Open the [latest release](https://github.com/JoHaile/fidelkeys/releases/latest)
   and download `FidelKeys.exe` (and `SHA256SUMS.txt` if you want to verify it).
2. **Optional — verify the checksum** in PowerShell:

   ```powershell
   Get-FileHash .\FidelKeys.exe -Algorithm SHA256
   ```

   Compare the result with the matching line in `SHA256SUMS.txt`.
3. Run `FidelKeys.exe`. It starts in the notification area — on Windows 11 you
   may need to click the `^` chevron next to the clock. Drag the green **ሰ**
   icon onto the taskbar to keep it visible.
4. Click into any text box and type `selam ` → **ሰላም **.

> **Windows SmartScreen:** FidelKeys is not code-signed yet, so the first run
> may show "Windows protected your PC". Choose **More info → Run anyway**, or
> build from source below. No administrator rights are needed.

FidelKeys is currently a portable single file: to uninstall, quit it from the
tray menu and delete `FidelKeys.exe`. Its settings live in
`%APPDATA%\FidelKeys\settings.txt`. An installer is planned for a later
release.

## Modes

| Mode | What it does | Examples |
|---|---|---|
| **English (off)** | US QWERTY passes straight through | `selam` → `selam` |
| **Phonetic (SERA)** — fresh-install default | Type as you hear | `selam ` → ሰላም, `sA ` → ሳ, `amarNa ` → አማርኛ, `kremt ` → ክረምት |
| **Power Ge'ez (Original)** | Compatibility layout, one key per order | `slame ` → ሰላም, `xmareNa ` → አማርኛ, `kermete ` → ክረምት |

<p align="center">
  <img src="assets/icon/tray-icons.png" width="300" alt="Tray icons: grey A = English, green ሰ = Phonetic (SERA), amber ግ = Power Ge'ez">
</p>

The tray icon and its tooltip always show the active mode: grey **A** =
English, green **ሰ** = Phonetic (SERA), amber **ግ** = Power Ge'ez.

### Switching modes

- **Toggle hotkey — `Ctrl+Shift+Space`** switches English ↔ the Amharic layout
  you used last (`last_amharic`). The key is swallowed and holding it does not
  auto-repeat. The hotkey never jumps directly between the two Amharic
  layouts.
- **Left-click the tray icon** to cycle through every mode:
  **English → Phonetic (SERA) → Power Ge'ez → English**.
- **Right-click the tray icon** for the menu: **Settings…**, English,
  Amharic – Phonetic (SERA), Amharic – Power Ge'ez, **Switch** (same as the
  hotkey), and **Exit**.
- With notifications on (the default), switching with the hotkey shows a
  small tray balloon naming the new mode. Tray clicks never pop a balloon.

### How typing works

While typing Amharic, FidelKeys buffers a consonant until the next key settles
its vowel (`s` waits, then `e` commits ሰ). Space, Enter and Tab commit the
pending syllable and then pass through. Backspace edits the pending keys
first; Escape cancels them. Shift+letter works mid-word, Caps Lock is ignored
in Amharic modes, and Ctrl/Alt/Win shortcuts flush pending text and pass
through untouched.

If you stop typing with a letter still buffered — for example a lone `q` → ቅ
— it is written after a short pause (500 ms by default, adjustable 200–1000 ms
in the panel). A mouse click writes it before the click moves the caret, so a
lone letter always appears where you meant it. See
[`docs/layout-spec.md`](docs/layout-spec.md) for the complete, frozen rules
and [`docs/layout-research.md`](docs/layout-research.md) for why the layouts
look the way they do.

## Control panel

Right-click the tray icon and choose **Settings…**. The panel lives in the
same FidelKeys process — it is not a second app.

- **− hides the panel** in the notification area; FidelKeys keeps running and
  typing. Choose **Settings…** again to reopen it. No balloon is shown when
  the panel opens, hides or is minimized.
- **✕ quits FidelKeys** completely (the tray icon disappears).

The interface uses a modern dark palette, rounded cards, Segoe UI Variable
(falling back to Segoe UI), Ebrima for Ethiopic, and Cascadia Mono (falling
back to Consolas) for key maps. Sidebar selection, segmented pills, toggles,
hover states and page changes are short ease-out animations; they become
instant when Windows' **Animation effects** setting is off. The animation
timer stops when nothing is moving, so idle CPU stays at zero.

| Page | What you can do |
|---|---|
| **General** | Pick the active mode, type in the **Try it** box and watch both layouts convert the same keys side by side (the real session is untouched), choose the hotkey's default Amharic layout, and see the current hotkey. |
| **Layouts** | Compare the two layouts, set either as the hotkey default, and browse the full **key map** — every rule of either layout, grouped by key, with search that matches keys (`kwa`), Ethiopic characters (`ሰ`) or Latin output. |
| **Hotkey** | Click **Change** and press a new shortcut, or reset to `Ctrl+Shift+Space`. A single key or Shift alone is rejected; combinations Windows already owns show a warning. |
| **Behavior** | Drag the pause-commit delay (200–1000 ms, default 500 ms), toggle click-to-commit and mode-change notifications, and turn **Start with Windows** on or off. |
| **About** | Version, the privacy summary, and buttons to open the settings folder or `settings.txt`. |

While the panel is in front, FidelKeys never translates or injects text into
it: Try-it keys go only to its preview engines, key-map search stays raw, the
hotkey recorder sees the exact keys pressed, and elsewhere only the global
toggle hotkey is active. The panel remembers its size and rescales on
high-DPI and multi-monitor setups.

### More screenshots

<p align="center">
  <img src="assets/screenshots/panel-layouts.png" width="410" alt="Layouts page with key map browser">
  <img src="assets/screenshots/panel-hotkey.png" width="410" alt="Hotkey page">
</p>
<p align="center">
  <img src="assets/screenshots/panel-behavior.png" width="410" alt="Behavior page">
  <img src="assets/screenshots/panel-about.png" width="410" alt="About page">
</p>

## Privacy

FidelKeys is built around a strict privacy contract:

- **No network calls of any kind.** No telemetry, no update checks, no crash
  reporting. The release build contains no networking code — a raw scan of
  the executable finds no networking DLL names or APIs (`ws2_32`, `winhttp`,
  `wininet`, `urlmon`, `dnsapi`, `ncrypt`, `schannel`, `WSAStartup`,
  `InternetOpen`, `WinHttpOpen`, `getaddrinfo`).
- **Never logs or stores typed text.** Nothing you type is recorded, saved or
  sent anywhere.
- **Only your settings are stored.** `%APPDATA%\FidelKeys\settings.txt` holds
  the active mode, the last Amharic layout, the hotkey, the control-panel
  preferences and the Start-with-Windows choice.
- **One optional registry value.** Turning on **Start with Windows** writes a
  single value under
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (no administrator
  rights needed) and removes it when turned off. Nothing is written unless
  you flip that switch.

## Settings

`%APPDATA%\FidelKeys\settings.txt` is plain `key=value` text, saved whenever a
setting changes:

```ini
mode=sera                  # english | sera | power
last_amharic=sera          # sera | power
hotkey=ctrl+shift+space
commit_delay_ms=500        # 200-1000 ms before a pending syllable commits
commit_on_click=on         # commit buffered text on mouse click
notify_on_switch=on        # tray balloon when the hotkey changes mode
start_with_windows=off     # also mirrored as an HKCU Run value
panel_size=860x660         # control panel client size (clamped 640-1600 x 460-1200)
```

Every value is validated on load; a missing or invalid value falls back to its
default and never stops FidelKeys from starting. Booleans accept `on`/`off`,
`true`/`false`, `yes`/`no` and `1`/`0`.

## Build from source

You need Rust installed ([rustup.rs](https://rustup.rs)) and either the MSVC
build tools or the GNU toolchain (`stable-x86_64-pc-windows-gnu` works without
MinGW because the `windows` crate is pinned to `0.58.0`, which ships prebuilt
import libraries). Run these from the project folder in PowerShell:

| Command | What it does |
|---|---|
| `cargo test --workspace` | Runs every automated test. Each group should end with `test result: ok`. |
| `cargo build --release --workspace` | Builds the optimized programs into `target\release\`. |
| `powershell -ExecutionPolicy Bypass -File tools\build-release.ps1` | Builds the release exe, embeds the app icon and version resource, and copies the single portable `FidelKeys.exe` plus `SHA256SUMS.txt` into `dist\`. Requires Python 3. |
| `cargo run -p fidelkeys-cli -- sera selam` | Runs the terminal demo of the typing engine on `selam` in SERA (prints `ሰላም`). Use `power slame` for Power Ge'ez; add `--codepoints` to print `U+XXXX` values. |
| `cargo run -p fidelkeys-app` | Starts the tray app as a debug build (a console window stays open; closing it stops the app). |
| `node tools/derive-profiles.mjs` | Only when changing layouts: regenerates the TSV profiles from the snapshots in `research/` and re-checks the corpus. |

A few words on Cargo: `cargo test` compiles your code and runs its tests;
`cargo build` only compiles; `cargo run` compiles and runs. Adding `--release`
turns on size/speed optimizations and makes a small standalone exe. The first
build downloads and compiles the `windows` crate and takes a minute or two;
later builds take seconds. Starting `FidelKeys.exe` a second time while it is
already running shows an "already running" message (one copy per logon
session).

## Status and verification

**FidelKeys 0.1.0** is the first public release. The core tray app, typing
engine, both layouts, settings, tray mode cycle, hotkey recorder and control
panel are implemented and tested. Not in 0.1.0 yet: an installer, code signing,
custom profiles, per-app preferences, and the optional TSF composition spike.

Verified on Windows 11 Pro build 26300 (`stable-x86_64-pc-windows-gnu`
1.100.1):

- `cargo test --workspace` — **93 tests pass** (7 engine + 5 golden-corpus +
  1 doctest in `keyboard-core`, and 80 in `fidelkeys-app` covering hotkey
  parsing and warnings, key map, session including the tray mode cycle, key
  policy, settings, the tray-click gate, Try-it preview, hotkey recorder,
  key-map browser, panel key capture, the delay slider and animation state).
- `cargo build --release --workspace` — `target\release\FidelKeys.exe` is
  **451,584 bytes** on the GNU toolchain (`stable-x86_64-pc-windows-gnu`);
  the icon-and-version-stamped `dist\FidelKeys.exe` from
  `tools\build-release.ps1` is **464,896 bytes (~454 KB)** there. The GitHub
  release workflow builds with the MSVC toolchain and publishes
  `FidelKeys.exe` at **335,360 bytes (~328 KB)**; both were launched and
  checked for version `0.1.0` and their SHA256 checksums. The
  `fidelkeys-cli.exe` demo is 288,256 bytes. The release build has no console
  window.
- Live smoke tests on this machine: SERA and Power Ge'ez typing via synthetic
  keyboard input, pending-buffer Backspace, the toggle hotkey and
  `last_amharic` persistence, lone-key pause commit and click commit, settings
  load/save, tray icon registration and rendering, tray left-click switching
  modes with typed text following, and the control panel's five pages,
  animations, dark title bar, minimize-to-tray and reopen flow.

**Not yet verified live — please check by hand:** typing in Notepad and a
browser after the UI rewrite (the typing engine and hooks were not changed),
display scaling other than 100% or mixed-DPI multi-monitor setups, toggling
Windows' "Show animations" off while the panel is open, a physical
three-mode click cycle with typing in Notepad/a browser (the callback path
and cycle are covered by automated and posted-message checks), Direct2D
device loss / its fallback dialog, elevated/UWP apps, and the single-instance
message box.

The complete manual verification checklist lives in
[`docs/manual-testing.md`](docs/manual-testing.md). The most important checks
are: type `selam ` in Notepad and a browser, press `Ctrl+Shift+Space` to toggle
English/Amharic, left-click the tray icon to cycle all three modes,
right-click → **Power Ge'ez** and type `slame `, then open **Settings…** and
try the Try-it box, key map, hotkey recorder, behavior switches and About
buttons.

## Known limitations

- **Pause commits are 500 ms by default.** A consonant waits for its vowel, so
  if you pause longer than the delay mid-syllable (`q`, wait, `a`), the `q` is
  committed alone as ቅ and the `a` starts a new syllable (አ) instead of making
  ቃ. Type consonant and vowel within the delay, or raise the delay up to
  1000 ms on the Behavior page.
- **Mouse clicks** commit pending text at the old caret before the click is
  delivered when click-commit is on (the default). A click the mouse hook
  cannot observe (touch, pen, or a more privileged process) falls back to the
  pause commit, which may place the letter at the new caret. Turning
  click-commit off makes every commit wait for the pause delay or the next
  key.
- **Elevated (administrator) windows:** Windows blocks `SendInput` text from a
  standard-privilege app to an elevated one, so typing there produces nothing
  (keys are swallowed). Run FidelKeys elevated as well if you need to type
  into elevated apps.
- **UWP / Store apps and games using DirectInput/raw input** may ignore
  injected Unicode.
- **Password fields** are treated like any other text box.
- **Input assumes US QWERTY key positions.** Caps Lock is ignored in Amharic
  modes (only Shift decides case).
- **Control panel rendering and title bar:** the panel uses Direct2D and
  DirectWrite (Windows 10/11). If Direct2D cannot initialize, a one-time error
  dialog explains that typing still works and the panel may be blank. The dark
  title bar needs Windows 10 1809+ or Windows 11; rounded corners and matched
  caption/border colours are Windows 11 only. Fonts fall back in order: Segoe
  UI Variable → Segoe UI, Ebrima, Cascadia Mono → Consolas.
- **AltGr and every Ctrl/Alt/Win combination** pass straight through; they are
  not transliterated.
- **No installer or code signing yet.** Run `dist\FidelKeys.exe` directly.
- **The optional TSF spike** (real composition instead of `SendInput`) has not
  been started; hook-based injection is the v0.1 approach.

## Repository layout

| Path | What it is |
|---|---|
| `crates/keyboard-core` | Pure, OS-independent prefix typing engine + the two TSV profiles + golden corpus tests |
| `crates/fidelkeys-cli` | Tiny terminal demo of the engine |
| `crates/fidelkeys-app` | Tray app + control panel. Pure modules: `hotkey.rs`, `keymap.rs`, `policy.rs`, `session.rs`, `settings.rs`, `trayclick.rs`. Windows shell: `win/mod.rs`, `win/hook.rs`, `win/inject.rs`, `win/tray.rs`, `win/icon.rs`, `win/panel.rs`, `win/startup.rs`. Panel UI: `ui/mod.rs`, `ui/anim.rs`, `ui/theme.rs`, `ui/paint.rs` (Direct2D/DirectWrite), `ui/preview.rs`, `ui/record.rs`, `ui/keymap.rs`, `ui/pages/*` |
| `assets/` | App icon, tray icon previews and control-panel screenshots |
| `tools/derive-profiles.mjs` | Regenerates the profiles from the upstream keyboard sources |
| `tools/make_icon.ps1`, `tools/set_icon.py` | Generate the icon assets and embed the icon + version resource into the exe |
| `tools/build-release.ps1` | One-command release build → `dist\FidelKeys.exe` + `SHA256SUMS.txt` |
| `research/` | Read-only upstream snapshots (GFF Amharic 3.3, SIL Ethiopic Power-G 1.2.6; both MIT) |
| `docs/layout-spec.md` | Frozen layout specification, modes, settings, limitations |
| `docs/layout-research.md` | Layout provenance and the decision record |
| `.github/workflows/` | CI (test + release build) and tag-driven GitHub Releases |

## Roadmap

- **0.1.x** — fixes and polish from real-world feedback; installer
  (Inno Setup) and signed releases.
- **Later** — custom profiles, per-app preferences, and a time-boxed TSF
  composition spike. Out of scope for v1: suggestions, personal dictionary,
  keyboard viewer, onboarding, typing stats, extra layouts.

## Contributing

Issues and pull requests are welcome! See [`CONTRIBUTING.md`](CONTRIBUTING.md)
for the short version: build and test locally, keep `keyboard-core`
dependency-free, do not add network calls or new persisted settings, and never
change a mapping without updating the generator, TSV profiles, golden corpus
and `docs/layout-spec.md` together. For security reports, please use GitHub's
private vulnerability reporting rather than a public issue.

## License and credits

FidelKeys is released under the [MIT License](LICENSE).

The typing tables are derived from
[GFF Amharic 3.3](https://github.com/keymanapp/keyboards/tree/master/release/gff/gff_amharic)
(© Geʿez Frontier Foundation) and
[SIL Ethiopic Power-G 1.2.6](https://github.com/keymanapp/keyboards/tree/master/release/sil/sil_ethiopic_power_g)
(© SIL Ethiopia), both MIT licensed; see
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md). The Windows shell uses the
[`windows`](https://crates.io/crates/windows) crate (MIT OR Apache-2.0). The
core engine and CLI have no third-party dependencies.

<p align="center"><sub>Made for everyone who writes Amharic on Windows. ኢትዮጵያ ለዘላለም!</sub></p>
