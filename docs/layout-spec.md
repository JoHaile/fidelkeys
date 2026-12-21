# FidelKeys — frozen layout specification

**Frozen:** 2026-12-19, after the owner chose the everyday default
(see `docs/layout-research.md` §7).

Changing anything on this page means changing
`crates/keyboard-core/profiles/*.tsv` (through `tools/derive-profiles.mjs`),
the golden corpus in `crates/keyboard-core/tests/corpus.rs`, and this file
together.

## 1. Modes

| Mode | Internal name | Profile | Meaning |
|---|---|---|---|
| English | `english` | – | Keys pass straight through. This is "off". |
| Amharic · Phonetic | `sera` | `crates/keyboard-core/profiles/sera_phonetic.tsv` | **Everyday default.** Type as you hear: `selam` → ሰላም. Derived from GFF Amharic 3.3 (SERA). |
| Amharic · Power Ge'ez | `power` | `crates/keyboard-core/profiles/power_geez.tsv` | Compatibility mode. `slame` → ሰላም. Derived from SIL Ethiopic Power-G 1.2.6 (Original Power Ge'ez). |

- A fresh install starts in **Phonetic (SERA)**.
- `last_amharic` remembers the last Amharic layout used (`sera` or `power`).
- **Toggle hotkey** (default `Ctrl+Shift+Space`): English → `last_amharic`;
  `last_amharic` → English. It never toggles directly between the two
  Amharic layouts. (Alt is avoided on purpose: swallowing the letter of an
  Alt+letter combination would leave the foreground app seeing Alt pressed
  and released alone, which activates its menu bar.)
- **Tray left-click** cycles through every mode: English → Phonetic (SERA) →
  Power Ge'ez → English. Entering an Amharic mode also updates
  `last_amharic`, so the hotkey still returns to the Amharic layout used
  most recently. The tray menu's "Switch English / Amharic" item does the
  same as the hotkey.
- Switching mode always flushes pending text into the document first
  (using the old layout), then clears the buffer.

## 2. Engine behaviour (both Amharic layouts)

- **Silent buffering.** Keys are collected while they could still grow into
  a longer rule. When the next key makes the sequence unambiguous, the
  resulting Ethiopic text is committed. Nothing is shown provisionally and
  Backspace is never sent to the document to "replace" a character.
- **Pause commit (idle).** A buffer that is still waiting when the user
  stops typing is committed after the pause delay — 500 ms by default, and
  adjustable from the control panel between 200 and 1000 ms
  (`commit_delay_ms` in `settings.txt`, read by `sync_commit_timer` in
  `win/mod.rs`). This is what makes a lone consonant appear (`q` → ቅ) without
  pressing another key; every key press restarts the countdown. The
  trade-off: pausing longer than the delay between a consonant and its vowel
  (`q`, wait, `a`) gives ቅ then አ instead of ቃ.
- **Mouse click commit.** A mouse button-down commits buffered text *before*
  the click reaches the application, so the letter lands where it was typed
  rather than at the new caret or in another window. The mouse hook never
  swallows mouse events; if it cannot be installed the pause commit still
  applies. The user can turn click-commit off (`commit_on_click=off`); the
  pause commit still applies either way.
- **Longest match on flush.** If pending keys cannot be extended, the longest
  prefix that is a complete rule is committed and the rest is kept as typed.
- **Boundaries.** Space, Enter and Tab flush pending text, then the key
  itself passes through unchanged. Escape cancels pending keys (nothing is
  inserted) and is swallowed; Escape with nothing pending passes through.
- **Backspace** removes the last *pending* key (swallowed) when the buffer is
  non-empty. With an empty buffer it passes through to the document.
- **Pass-through and flush.** Any Ctrl, Alt (including AltGr), or Win key
  combination, any navigation/function key, and any key that is not a rule
  flushes pending text (if any) and then passes through normally.
- **Modifier keys on their own** (Shift, Ctrl, Alt, Win) pass through without
  flushing, so a shifted or modified letter resolves pending text at the
  letter key itself (`s` then Shift+`a` → ሳ, `s` then Ctrl+`c` → ስ then Copy).
- **Unmapped characters** (for example `!` or digits in SERA) are inserted
  literally.
- **Caps Lock is ignored in Amharic modes.** Uppercase letters come from
  Shift only (`S` → ጽ, `x` → ሽ, `H` → ሕ …), matching the upstream keyboard's
  `CapsAlwaysOff`. English mode passes Caps Lock through untouched.
- **Auto-repeat** feeds the engine repeatedly, like typing the key again.
- Input is assumed to be the standard **US QWERTY** key positions.

### 2.1 Control panel keys

The control panel (opened from the tray menu: **Settings…**) is a normal
window in the same process and on the same thread as the hooks. While it is
the foreground window the keyboard hook never runs the typing rules on keys
aimed at it, and FidelKeys never injects text into it:

- **Hotkey recorder:** while the Hotkey page is listening, every key goes
  straight to the panel so the pressed combination can be captured. Esc
  cancels; leaving the panel or clicking elsewhere cancels too.
- **Try-it box:** while the box has focus on the General page, translated
  keys (letters, Space, Enter, Tab, Backspace, Escape) are swallowed and fed
  to two dedicated preview engines (SERA and Power Ge'ez) that render both
  results side by side. The real session and the active mode are untouched.
  Modifiers and Ctrl/Alt/Win shortcuts pass through.
- **Key-map search box:** on the Layouts page its text field receives raw
  characters through normal window messages, whatever mode FidelKeys is in.
- **Anywhere else in the panel:** only the global toggle hotkey is handled
  (it still switches English ↔ last Amharic layout; any flushed pending text
  is dropped rather than typed into the panel). All other keys pass through
  and are ignored by the panel.
- **Title-bar minimize (−)** hides the panel in the notification area
  without quitting: the window is hidden, transient hover/press/drag and
  recorder state is cleared, and typing keeps working. Right-click the tray
  icon → **Settings…** reopens and focuses the panel. **Closing the panel**
  with the title-bar ✕ quits FidelKeys completely. No tray balloon is shown
  when the panel opens or is minimized; a quiet note in the sidebar above
  the status card explains both buttons and how to reopen the panel, and the
  notice flags are in memory only (never written to `settings.txt`). Mode
  changes made from the panel never inject flushed text into the panel.

The panel is per-monitor DPI aware (v2); it starts at the size saved in
`panel_size` (860×660 logical pixels by default) centred in the work area.
All layout is expressed in logical pixels and scaled by the window DPI.

- **Painting:** Direct2D + DirectWrite behind the `Painter` facade in
  `ui/paint.rs` (antialiased rounded shapes, DIP-scaled strokes, ClearType
  text, sub-pixel-free paragraph layout). Fonts: Segoe UI Variable → Segoe
  UI for UI text, Ebrima for Ethiopic, Cascadia Mono → Consolas for key
  maps. If a Direct2D target is lost the panel repaints and recreates it; if
  Direct2D cannot initialize at all, a one-time error dialog says typing
  still works. The tray icons (`win/icon.rs`) are rasterized at 4× the
  system small-icon size and box-filtered down with 8-bit alpha.
- **Window frame:** dark title bar via DWM (`DWMWA_USE_IMMERSIVE_DARK_MODE`,
  Windows 10 1809+/Windows 11); on Windows 11 the window gets rounded
  corners (`DWMWA_WINDOW_CORNER_PREFERENCE`) and caption, text and border
  colours matched to the panel palette. Older Windows 10 builds keep their
  light title bar and square corners.
- **Motion:** pure state in `ui/anim.rs` with time-based (~120–240 ms)
  ease-out tweening of the sidebar selection pill, the mode/layout/keymap
  segmented pills, toggle knobs, hover/press colours and a short page
  fade/slide. Hit rectangles are still recorded from the final layout, so
  clicks never follow a moving visual. The 16 ms animation timer exists only
  while a transition is in flight and is killed when everything settles, so
  idle CPU is zero. When Windows' "Show animations" client-area animation
  setting is off (`SPI_GETCLIENTAREAANIMATION`), all transitions complete
  instantly; the setting is re-read on `WM_SETTINGCHANGE`.

## 3. The two profiles

### 3.1 SERA phonetic (`sera_phonetic`, 932 rules)

- Consonants (bare = 6th order) + vowels `e u i a ie o` →
  orders 1, 2, 3, 4, 5, 6 (bare), 7.
- Uppercase vowel keys `E U I A O` behave exactly like the lowercase ones
  (`sA` → ሳ, `sIE` → ሴ, `TA` → ጣ), matching the GFF keyboard. Other capitals
  are different consonants (`S` → ጽ, `T` → ጥ, `N` → ኝ, `H` → ሕ …).
- Lone vowels: `a A` → አ, `u U` → ኡ, `i I` → ኢ, `e E` → እ, `o O` → ኦ,
  `ie`/`IE`/`Ie`/`iE` → ኤ.
- Labiovelars: 2nd order + `a` (`kua`/`kuA` → ኳ, `bua` → ቧ …); special sets
  for the `h` family (`hue` → ኈ, `huu` → ኍ, `hui` → ኊ, `hua` → ኋ,
  `huie` → ኌ) and for `k`, `q`, `g` (`kue` → ኰ, `kui` → ኲ, `kua` → ኳ,
  `kuie` → ኴ, `kuu` → ኵ, `qua` → ቋ, `gue` → ጐ, `gua` → ጓ).
- Punctuation: `:` → ፡, `::` → ።, `,` → ፣, `,,` → ፥, `;` → ፤, `;;` → `;`,
  `<` → ‹, `<<` → «, `>` → ›, `>>` → »; `.` stays `.`.
- Gemination mark: `_` → U+135F.
- Numerals: `#1` … `#9` → ፩ … ፱ (single digits only in v1).
- Not yet in the profile: double-strike ancient alternates (ስ+ስ → ሥ,
  ህ+ህ → ኅ, ጽ+ጽ → ፅ), composite numerals, rare/archaic blocks.

### 3.2 Original Power Ge'ez (`power_geez`, 438 rules)

- Consonants (bare = 1st order) + vowels `u i a y e o O` → orders
  2, 3, 4, 5, 6, 7, 8.
- Lone vowels: `a` → ኣ, `u` → ኡ, `i` → ኢ, `e` → እ, `o` → ኦ, `W` → ኧ,
  `x` → አ; `U I A E O` → ዑ ዒ ዓ ዔ ዖ.
- Labiovelars / W-diphthongs: `kW`, `kWa` → ኳ; `kWu` → ኵ, `kWi` → ኲ,
  `kWy` → ኴ, `kWo` → ኰ; `lW` → ሏ, `mWa` → ሟ, `bW` → ቧ, `gWa` → ጓ …
- Ancient alternates: `h[` → ኀ, `H[` → ኸ, `s[` → ሠ, `t[` → ጸ, `T[` → ፀ.
- Punctuation: `:` → ፡, `::` → ፨, `:::` → ፡, `.` → ።, `..` → `.`,
  `,` → ፥, `,,` → ፣, `;` → ፤, `:-` → ፦, `:.` → ፧, `./` → ፠,
  `<<`/`<"` → «, `<'` → ‹, `>>`/`>"` → », `>'` → ›.
- Numerals: `1*` … `9*` → ፩ … ፱ (single digits only in v1).
- Not yet in the profile: dead keys (`'`, `y`, `R`, `M`, `B`), diacritics,
  `#`/`=` extra letters, composite numerals, rota/context quirks.

## 4. Canonical word corpus

These rows are checked by `crates/keyboard-core/tests/corpus.rs`
(`real_words_from_layout_research` and the two profile tests):

| Word | SERA keys | Power Ge'ez keys |
|---|---|---|
| ሰላም | `selam` | `slame` |
| አማርኛ | `amarNa` | `xmareNa` |
| ኢትዮጵያ | `ityoPya` | `iteYoPeYa` |
| ክረምት | `kremt` | `kermete` |
| ጾም | `Som` | `Fome` |
| ጊዜ | `gizie` | `gizy` |
| መጽሐፍ | `meSHef` | `mFeHfe` |
| ቤት | `biet` | `byte` |
| ውሃ | `wha` | `weha` |
| እንጀራ | `enjera` | `enejra` |
| ቡና | `buna` | `buna` |
| አመሰግናለሁ | `amesegnalehu` | `xmsgenalhu` |
| ጤና ይስጥልኝ | `Tiena ysTlN` | `Tyna YeseTeleNe` |
| ደህና ሁን | `dehna hun` | `dhena hune` |

Plus full family checks (all seven orders of `h l T S C N x c k K` and five
labiovelars), lone vowels, punctuation and numerals in the same test file.

## 5. Defaults and settings

| Setting | Default | Allowed values |
|---|---|---|
| `mode` | `sera` | `english`, `sera`, `power` |
| `last_amharic` | `sera` | `sera`, `power` |
| `hotkey` | `ctrl+shift+space` | one or more of `ctrl`, `alt`, `shift`, `win` + one key (`a`–`z`, `0`–`9`, `f1`–`f12`, `space`, `` ` ``, `-`, `=`, `,`, `.`, `/`, `;`, `'`, `[`, `]`, `\`) |
| `commit_delay_ms` | `500` | integer, clamped to 200–1000 |
| `commit_on_click` | `on` | `on`/`off` (also `true`/`false`, `yes`/`no`, `1`/`0`) |
| `notify_on_switch` | `on` | same boolean spellings; tray balloon when the hotkey changes mode |
| `start_with_windows` | `off` | same boolean spellings; mirrors the HKCU Run entry (below) |
| `panel_size` | `860x660` | `WIDTHxHEIGHT` (or `WIDTH,HEIGHT`), clamped to 640–1600 × 460–1200 logical pixels |

- The hotkey must include at least one of Ctrl/Alt/Win (Shift alone is not
  enough, and a bare key is rejected). Combinations Windows has already
  claimed (Win+L/D/E/R/I/X/S/A, Win+Space, Alt+F4, Alt+Space, Ctrl+Esc,
  Ctrl+Shift+Esc) are accepted but the panel shows a warning.
- Settings live in `%APPDATA%\FidelKeys\settings.txt` as plain `key=value`
  lines. Any unreadable or invalid value falls back to its default without
  refusing to start; the file is re-validated on every load. Unknown keys
  are ignored and `#`/`;` start comments.
- **Start with Windows** is the only thing outside `settings.txt` that
  FidelKeys changes: turning it on writes `"<full path>\FidelKeys.exe"` as
  the value `FidelKeys` under
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (no administrator
  rights needed). Turning it off deletes that value. It is only written when
  the user flips the switch in the panel.
- Nothing else is stored: no typed text, no window titles, no history.
- FidelKeys makes **no network calls of any kind**.

## 6. Known limitations accepted for v1

- A mouse click commits pending text at the old caret before the click moves
  the caret. Clicks the low-level mouse hook cannot observe (for example
  clicks handled by a more privileged process, or touch/pen input) fall back
  to the pause commit, which may then place the letter at the new caret.
  Text is never left waiting invisibly for longer than the pause delay
  (500 ms by default, at most 1000 ms). Turning click-commit off in the panel
  makes every pause-commit-only.
- Pausing longer than the pause delay in the middle of a syllable (`q`, wait,
  `a`) commits `q` on its own (ቅ), so the vowel after the pause starts a new
  syllable (አ) instead of forming ቃ. Keep consonant and vowel within the same
  half second, or keep typing without pausing.
- The control panel is painted with Direct2D/DirectWrite (Windows 10/11)
  using system fonts with fallbacks (Segoe UI Variable → Segoe UI, Ebrima,
  Cascadia Mono → Consolas). The dark title bar needs Windows 10 1809+ /
  Windows 11; rounded corners and matched caption/border colours are Windows
  11 only (Windows 10 keeps square corners and its own border). If Direct2D
  fails to initialize, a one-time dialog is shown and the panel may be blank
  while typing still works. Animations follow Windows' "Show animations"
  setting and are skipped when it is off. The panel shows no tray balloon on
  open or minimize; only the optional `notify_on_switch` balloon can fire
  from a mode switch, and it depends on Windows notification settings being
  enabled.
- Windows Store (UWP) apps and games using DirectInput/raw input may ignore
  injected Unicode or not deliver keys to a low-level hook.
- Elevated (administrator) windows: Windows drops `SendInput` text sent from
  a standard-privilege app to an elevated one, so typed keys are swallowed
  there without producing Amharic (or English) characters. Run FidelKeys at
  the same privilege level as the target app if you need this.
- Password fields are treated like any other edit box (the app cannot
  reliably tell what is a password field from a low-level hook).
