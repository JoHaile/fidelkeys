# FidelKeys — layout research and candidate comparison

**Status:** research done; **decision made on 2026-12-19: the owner chose
SERA phonetic as the everyday default**, with Original Power Ge'ez as the
second Amharic mode. The frozen conventions live in `docs/layout-spec.md`.

This document answers one question:

> When you type on an English keyboard in FidelKeys, which Amharic letter
> comes out for which keys?

It compares the two real-world conventions the project is built around, on
everyday words, and lists the small print that has to be decided for each.
Every key sequence in the tables below was run through the Rust engine
(`crates/keyboard-core`) and its output checked character for character.

---

## 1. The short version

| | **Candidate A — SERA phonetic** | **Candidate B — Original Power Ge'ez** |
|---|---|---|
| Source we verified | GFF Amharic 3.3 (Geʾez Frontier Foundation, Keyman) | SIL Ethiopic Power-G 1.2.6 (SIL Ethiopia, Keyman) |
| Licence | MIT | MIT |
| A bare consonant key gives… | the **6th order**: `s` → ስ, `m` → ም, `l` → ል | the **1st order**: `s` → ሰ, `m` → መ, `l` → ለ |
| Vowels | `e`→1st, `u`→2nd, `i`→3rd, `a`→4th, `ie`→5th, `o`→7th | `u`→2nd, `i`→3rd, `a`→4th, `y`→5th, `e`→6th, `o`→7th, `O`→8th |
| "peace" | `selam` | `slame` |
| "time" | `gizie` | `gizy` |
| "thank you" | `amesegnalehu` | `xmsgenalhu` |
| "goodbye" | `dehna hun` | `dhena hune` |
| Feel | Type roughly how the word sounds, syllable by syllable | Each key is one letter-family or one vowel; frequent extra vowel key for the 6th order |
| Who knows it | People who learned Amharic typing phonetically (school, Keyman/GFF, Microsoft IME-like habits) | People who learned the older Power Ge'ez layout |
| Fits Brief B's "type `selam`, get ሰላም" | Yes, exactly | No — `selam` gives ስላመ, "peace" needs `slame` |

**My recommendation:** default to **Candidate A (SERA phonetic)** for the
everyday typing mode, and keep **Candidate B (Original Power Ge'ez)** as the
second mode. That matches the brief's definition of phonetic mode, and the
second mode is still there for anyone who learned Power Ge'ez.

The choice is yours. See §7 for how to answer.

---

## 2. How each convention thinks about a Ge'ez letter

Every Amharic letter in the main syllabary is a **consonant family** (ሰ, ለ, መ …)
with up to **seven vowel orders**:

| Order | Name | ሰ family | ለ family | መ family |
|---|---|---|---|---|
| 1st | ግዕዝ (ge'ez) | ሰ | ለ | መ |
| 2nd | ካዕብ (ka'eb) | ሱ | ሉ | ሙ |
| 3rd | ሣልስ (saləs) | ሲ | ሊ | ሚ |
| 4th | ራብዕ (rabə') | ሳ | ላ | ማ |
| 5th | ኃምስ (haməs) | ሴ | ሌ | ሜ |
| 6th | ሳድስ (sadəs) | ስ | ል | ም |
| 7th | ሳብዕ (sabə') | ሶ | ሎ | ሞ |

The two candidates differ in **which order a bare key produces** and in
**which vowel keys they use**.

### 2.1 Candidate A — SERA phonetic (GFF Amharic 3.3)

A consonant key is the 6th order, and adding a vowel key changes the order:

| Typed keys | Output | Why |
|---|---|---|
| `s` | ስ | bare consonant = 6th order |
| `se` | ሰ | `e` = 1st order |
| `su` | ሱ | `u` = 2nd order |
| `si` | ሲ | `i` = 3rd order |
| `sa` | ሳ | `a` = 4th order |
| `sie` | ሴ | `ie` = 5th order |
| `so` | ሶ | `o` = 7th order |

Key families that are not just "same letter, different case":

| Key(s) | Family | Example |
|---|---|---|
| `h` / `H` | ሀ / ሐ | `he` → ሀ, `He` → ሐ, `h` → ህ, `H` → ሕ |
| `x` | ሸ | `xe` → ሸ, `x` → ሽ |
| `c` / `C` | ቸ / ጨ | `ce` → ቸ, `Ce` → ጨ |
| `N` | ኘ | `Ne` → ኘ, `N` → ኝ |
| `T` / `C` / `P` / `S` | ጠ / ጨ / ጰ / ጸ | `Te` → ጠ, `Se` → ጸ |
| `K` | ኸ | `Ke` → ኸ, `K` → ኽ |
| `z` / `Z` | ዘ / ዠ | `ze` → ዘ, `Ze` → ዠ |
| `y` / `d` / `j` / `g` / `f` / `p` / `k` / `q` / `b` / `v` / `t` / `r` / `m` / `l` / `n` / `w` | the obvious family | `le` → ለ, `lu` → ሉ … |

Other rules in the convention:

- **Lone vowels** (start of a word): `a` → አ, `u` → ኡ, `i` → ኢ, `e` → እ,
  `o` → ኦ, `ie` → ኤ. Uppercase vowels `E U I A O` work like the lowercase
  ones, both alone and after a consonant (`sA` → ሳ, `sIE` → ሴ).
- **Labiovelars** (rounded lips): type the 2nd order then `a` —
  `kua` → ኳ, `bua` → ቧ, `gua` → ጓ. The `h`, `k`, `q`, `g` families also have
  special forms (`hue` → ኈ, `kue` → ኰ, `kui` → ኲ, `kuie` → ኴ, `qua` → ቋ).
- **Punctuation** is Amharic-first: `:` → ፡, `::` → ።, `,` → ፣, `,,` → ፥,
  `;` → ፤; `<` → ‹, `<<` → «, `>` → ›, `>>` → ». A plain `.` stays `.`.
- **Ethiopic numerals:** `#1` → ፩ … `#9` → ፱.
- **Gemination mark:** `_` → U+135F (፟), the small mark over a consonant.
- **Ancient alternates** (upstream): double-strike — ስ then `s` → ሥ,
  ህ then `h` → ኅ, ጽ then `S` → ፅ.

### 2.2 Candidate B — Original Power Ge'ez (SIL Ethiopic Power-G 1.2.6)

A bare consonant key is the **1st order**; vowels are added the same way, but
`e` is the 6th order and `y` is the 5th:

| Typed keys | Output | Why |
|---|---|---|
| `s` | ሰ | bare consonant = 1st order |
| `su` | ሱ | `u` = 2nd order |
| `si` | ሲ | `i` = 3rd order |
| `sa` | ሳ | `a` = 4th order |
| `sy` | ሴ | `y` = 5th order |
| `se` | ስ | `e` = 6th order |
| `so` | ሶ | `o` = 7th order |
| `sO` | ሷ | `O` = 8th order (where it exists) |

Here capital letters are mostly **different consonants**:

| Key | Family | Key | Family |
|---|---|---|---|
| `h` / `H` | ሀ / ሐ | `s` / `S` | ሰ / ሸ |
| `t` / `T` | ተ / ጠ | `c` / `C` | ቸ / ጨ |
| `p` / `P` | ፐ / ጰ | `f` / `F` | ፈ / ጸ |
| `v` / `V` | ቨ / ፀ | `k` / `K` | ከ / ኸ |
| `q` / `Q` | ቀ / ቐ | `n` / `N` | ነ / ኘ |
| `z` / `Z` | ዘ / ዠ | `d` / `D` | ደ / ዸ |
| `g` / `G` | ገ / ጘ | `j` / `J` | ጀ / ሠ |
| `y` / `Y` | (dead key) / የ | `x` / `X` | አ / ዐ |
| `l` / `L` | ለ / ኀ | `b` | በ |
| `w` | ወ | `r` | ረ |
| `m` | መ | | |

Other rules in the convention:

- **Lone vowels:** `a` → ኣ, `u` → ኡ, `i` → ኢ, `e` → እ, `o` → ኦ, `W` → ኧ,
  `x` → አ; `U I A E O` → ዑ ዒ ዓ ዔ ዖ.
- **Labiovelars / "W" diphthongs:** `kW` or `kWa` → ኳ, `kWu` → ኵ,
  `kWi` → ኲ, `kWy` → ኴ, `kWo` → ኰ; `lW` → ሏ, `mWa` → ሟ, `gWa` → ጓ.
- **Ancient alternates:** `[` after `h`, `H`, `s`, `t`, `T` —
  `h[` → ኀ, `H[` → ኸ, `s[` → ሠ, `t[` → ጸ, `T[` → ፀ.
- **Punctuation** is even more Amharic-first: `:` → ፡, `::` → ፨, `.` → ።,
  `..` → `.`, `,` → ፥, `,,` → ፣, `;` → ፤, `<<` → «, `>>` → ».
- **Ethiopic numerals:** `1*` → ፩ … `9*` → ፱.

---

## 3. Twelve real words, side by side

Type the keys in the "SERA" column in phonetic mode and you get the word in
the first column; type the keys in the "Power Ge'ez" column in Power Ge'ez
mode and you get the same word. All rows verified against the engine.

| # | Word | Meaning | SERA phonetic keys | Power Ge'ez keys |
|---|---|---|---|---|
| 1 | ሰላም | peace / hello | `selam` | `slame` |
| 2 | አማርኛ | Amharic | `amarNa` | `xmareNa` |
| 3 | ኢትዮጵያ | Ethiopia | `ityoPya` | `iteYoPeYa` |
| 4 | ክረምት | rainy season / winter | `kremt` | `kermete` |
| 5 | ጾም | fast (religious) | `Som` | `Fome` |
| 6 | ጊዜ | time | `gizie` | `gizy` |
| 7 | መጽሐፍ | book | `meSHef` | `mFeHfe` |
| 8 | ቤት | house | `biet` | `byte` |
| 9 | ውሃ | water | `wha` | `weha` |
| 10 | እንጀራ | injera | `enjera` | `enejra` |
| 11 | ቡና | coffee | `buna` | `buna` |
| 12 | አመሰግናለሁ | thank you (I thank you) | `amesegnalehu` | `xmsgenalhu` |
| 13 | ጤና ይስጥልኝ | "may He give you health" (blessing) | `Tiena ysTlN` | `Tyna YeseTeleNe` |
| 14 | ደህና ሁን | goodbye / stay well | `dehna hun` | `dhena hune` |

What jumps out:

- **Same letters, different rhythm.** In SERA the word is typed roughly as
  it sounds (`se-lam`). In Power Ge'ez you type the family key, then the vowel
  (`s-la-me`), and the word-final 6th order needs an explicit `e`
  (ሰላም = `slame`, not `slam` — `slam` would be ሰላመ).
- **Both are fast once learned.** SERA is shorter for 6th-order endings
  (`selam`, `gizie`, `kremt`); Power Ge'ez is shorter for plain 1st-order
  consonants (`slame`, `buna`, `byte`).
- **The same English keys can mean different things.** `selam` → ሰላም in SERA
  but ስላመ in Power Ge'ez; `gizy` → ጊዜ in Power Ge'ez but ጊዝይ in SERA. The
  mode switch must be obvious (tray icon + hotkey) so nobody types in the
  wrong mode by accident.

---

## 4. The small print: conventions that have to be decided

These are the eight places where the two candidates (or upstream and v1)
differ. Unless noted, v1 follows the chosen candidate's own convention, so
that muscle memory from the source keyboard carries over.

| # | Convention | SERA (GFF) | Power Ge'ez (SIL) | v1 recommendation |
|---|---|---|---|---|
| 1 | Meaning of a bare consonant | 6th order (`s` → ስ) | 1st order (`s` → ሰ) | Follow the chosen layout exactly |
| 2 | 5th-order vowel | `ie` (`sie` → ሴ) | `y` (`sy` → ሴ) | Follow the chosen layout |
| 3 | Labiovelars | 2nd order + `a` (`kua` → ኳ); special `hue` → ኈ etc. | `W` diphthong (`kWa` → ኳ, `kWo` → ኰ) | Follow the chosen layout |
| 4 | "Hollow" / alternate consonants (ሀ vs ሐ vs ኀ, ሰ vs ሠ, ጸ vs ፀ) | different keys (`h` vs `H`, `s` vs `x`, `S` etc.); ancient ones by double-strike (`ss` → ሥ) | uppercase keys select the family (`H` → ሐ, `S` → ሸ); ancient ones with `[` (`s[` → ሠ, `h[` → ኀ) | Follow the chosen layout; ancient double-strike / `[` can land in a follow-up if time is short |
| 5 | Punctuation | `:` → ፡, `,` → ፣, `;` → ፤, `.` stays `.`; doubled keys give ። ፥ | `.` → ።, `,` → ፥, `::` → ፨; `..` gives a plain `.` | Follow the chosen layout. This is the most surprising thing for a new user — document it in the tray menu |
| 6 | Ethiopic numerals | `#1` … `#9` → ፩ … ፱ | `1*` … `9*` → ፩ … ፱ | v1: single digits only; composites (፲ ፻ ፼ via `0`) deferred |
| 7 | Gemination mark (U+135F) | `_` | not in the candidate profile | v1: include for SERA; optional for Power Ge'ez |
| 8 | Keys that are not rules (digits, symbols, unknown letters) | passed through as typed | passed through as typed | Always pass through literally — never drop a keystroke |

Two more engine-level conventions that apply to **both** candidates and are
already implemented and tested:

- **Silent buffering.** A consonant that could still take a vowel is held for
  a moment (`s` waits; `se` commits ሰ at once). At the end of a word the
  pending key commits automatically when Space, Enter, Tab or punctuation
  arrives. Nothing provisional is ever shown, so the app never has to press
  Backspace inside your document.
- **Backspace edits the buffer first.** While keys are pending, Backspace
  removes the last pending key instead of deleting text from the document.
  With nothing pending it behaves normally. Escape cancels the buffer.

---

## 5. Is there a third option?

- **Microsoft Amharic IME** (built into Windows 10/11, switched with
  Win+Space). Microsoft's documentation gives the example `kremt` or
  `kiremiti` → ክረምት. That is the same phonetic idea as Candidate A (bare
  consonant behaves like the 6th order; vowels attach to the consonant), so
  it is not a separate convention for us — it is evidence that the
  SERA-style family is the "standard" phonetic habit on Windows.
  FidelKeys does not depend on the Microsoft IME; it is only a reference.
- **Typewriter-style Power Ge'ez** (vowel-mark key pressed *before* the
  consonant). Already ruled out when you chose "Original Power Ge'ez". Kept
  here only for the record: it is a different muscle memory and a third layout
  we are not shipping in v1.

---

## 6. Provenance, licences, and prior art

We derived both candidate tables mechanically from the upstream keyboard
sources, which are kept as read-only snapshots under `research/`:

| Candidate | Upstream | Version | Licence | Snapshot |
|---|---|---|---|---|
| SERA phonetic | GFF Amharic (`keymanapp/keyboards`, `release/gff/gff_amharic`) | 3.3 | MIT © Geʾez Frontier Foundation | `research/gff_amharic/` |
| Power Ge'ez | SIL Ethiopic Power-G (`keymanapp/keyboards`, `release/sil/sil_ethiopic_power_g`) | 1.2.6 (2024-12-03) | MIT © SIL Ethiopia | `research/sil_power_g/` |

- `tools/derive-profiles.mjs` reads those `.kmn` files and writes
  `crates/keyboard-core/profiles/sera_phonetic.tsv` (932 rules) and
  `power_geez.tsv` (438 rules). It refuses to write anything if its own
  corpus check fails.
- Both upstream licences are MIT, so adapting the mapping data is allowed as
  long as the copyright notice is kept. A `THIRD_PARTY_NOTICES.md` will carry
  both notices; the upstream `LICENSE.md` files stay in `research/`.
- **Not used:** `mekuanentmesfin/power-geez` ("Power Ge'ez 2020 Ethiopia")
  has no licence, so nothing is borrowed from it.
- The brief's `NardosZebene/power-geez-2026` could not be resolved when we
  checked the GitHub API, so its claims are **unverified**; nothing here
  depends on it.
- Other prior art worth knowing about (not copied):
  - `Abdu1269/fidel-amharic` — MIT, Rust engine + Windows TSF input method +
    macOS/Linux frontends. Strong reference for the later TSF work.
  - `Fidel-Swift/Fidel-Swift-Keyboard` — paid Windows phonetic keyboard with
    `slame` → ሰላም style typing and an Alt+A toggle.
  - `kaazha/amharic-kb` — MIT, C++ keyboard-hook style app.

### What the candidate profiles cover today (and what they do not yet)

The profiles are **good enough to compare and to type normal words**, but
they are not yet the full upstream keyboards:

| Feature | SERA candidate | Power Ge'ez candidate |
|---|---|---|
| 7-order main syllabary | yes (36 consonant keys) | yes (37 consonant keys, + 8th order where it applies) |
| Lone vowels, labiovelars, punctuation, simple numerals | yes | yes |
| Ancient alternates / rare letters | not yet (double-strike) | `h[` `H[` `s[` `t[` `T[` only; `#`/`=` extras not yet |
| Composite Ethiopic numerals (፲ ፻ ፼) | not yet | not yet |
| Context-dependent corrections, dead keys (`'`, `R`, `M`, `B`, `y`, diacritics) | not yet | not yet |
| Extended/archaic Unicode blocks | not yet | not yet |

Anything listed as "not yet" is additive (new table rows) and does not
change the choice of default layout.

---

## 7. Decision (made 2026-12-19)

The owner chose **A — SERA phonetic** as the **everyday default**
(`selam` → ሰላም), with **B — Original Power Ge'ez** as mode 2
(`slame` → ሰላም), and English as the pass-through "off" mode.

The frozen conventions, profile contents, defaults and accepted limitations
are recorded in `docs/layout-spec.md`.

---

## Appendix — try it yourself

From the repository root in PowerShell:

```powershell
# build the demo program (once)
cargo build --release

# type in each convention
.\target\release\fidelkeys-cli.exe sera selam        # ሰላም
.\target\release\fidelkeys-cli.exe power slame       # ሰላም
.\target\release\fidelkeys-cli.exe sera "Tiena ysTlN" # ጤና ይስጥልኝ

# see the exact Unicode code points instead of the glyphs
.\target\release\fidelkeys-cli.exe power --codepoints "kermete"
```

- `cargo build --release` compiles an optimised program into
  `target\release\`. The CLI demo is currently about 280 KB.
- `cargo test` runs the engine unit tests plus the golden word corpus
  (`crates/keyboard-core/tests/corpus.rs`).
- The CLI switches the console to UTF-8 itself, so ሰላም shows correctly
  without `chcp 65001`.
