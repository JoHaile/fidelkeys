//! Golden corpus for the two candidate conventions.
//!
//! Every expectation here comes from the upstream keyboard source (see
//! research/) or from the worked examples in docs/layout-research.md.

use keyboard_core::{Disposition, Engine, Key, Profile};

/// Type `keys` into a fresh engine, treating space as a real space key.
fn type_keys(profile: Profile, keys: &str) -> String {
    let mut engine = Engine::new(profile);
    let mut out = String::new();
    for ch in keys.chars() {
        let key = if ch == ' ' { Key::Space } else { Key::Char(ch) };
        let outcome = engine.feed(key);
        out.push_str(&outcome.text);
        if outcome.disposition == Disposition::PassThrough && ch == ' ' {
            out.push(' ');
        }
    }
    out.push_str(&engine.flush());
    out
}

fn sera(keys: &str) -> String {
    type_keys(Profile::sera_phonetic(), keys)
}

fn power(keys: &str) -> String {
    type_keys(Profile::power_geez(), keys)
}

#[test]
fn sera_phonetic_corpus() {
    let cases: &[(&str, &str)] = &[
        // Words from the worked comparison (docs/layout-research.md)
        ("selam", "ሰላም"),
        ("amarNa", "አማርኛ"),
        ("kremt", "ክረምት"),
        ("Som", "ጾም"),
        ("ityoPya", "ኢትዮጵያ"),
        ("kua", "ኳ"),
        ("xro", "ሽሮ"),
        ("gizie", "ጊዜ"),
        ("cernet", "ቸርነት"),
        ("TienaysTlN", "ጤናይስጥልኝ"),
        // From the upstream GFF / Keyman documentation
        ("selam ", "ሰላም "),
        ("TienaysTlN", "ጤናይስጥልኝ"),
        // Whole syllabary families (all seven orders)
        ("he", "ሀ"), ("hu", "ሁ"), ("hi", "ሂ"), ("ha", "ሃ"), ("hie", "ሄ"), ("h", "ህ"), ("ho", "ሆ"),
        ("le", "ለ"), ("lu", "ሉ"), ("li", "ሊ"), ("la", "ላ"), ("lie", "ሌ"), ("l", "ል"), ("lo", "ሎ"),
        ("Te", "ጠ"), ("Tu", "ጡ"), ("Ti", "ጢ"), ("Ta", "ጣ"), ("Tie", "ጤ"), ("T", "ጥ"), ("To", "ጦ"),
        ("Se", "ጸ"), ("Su", "ጹ"), ("Si", "ጺ"), ("Sa", "ጻ"), ("Sie", "ጼ"), ("S", "ጽ"), ("So", "ጾ"),
        ("Ce", "ጨ"), ("Cu", "ጩ"), ("Ci", "ጪ"), ("Ca", "ጫ"), ("Cie", "ጬ"), ("C", "ጭ"), ("Co", "ጮ"),
        ("Ne", "ኘ"), ("Nu", "ኙ"), ("Ni", "ኚ"), ("Na", "ኛ"), ("Nie", "ኜ"), ("N", "ኝ"), ("No", "ኞ"),
        ("xe", "ሸ"), ("xu", "ሹ"), ("xi", "ሺ"), ("xa", "ሻ"), ("xie", "ሼ"), ("x", "ሽ"), ("xo", "ሾ"),
        ("ce", "ቸ"), ("cu", "ቹ"), ("ci", "ቺ"), ("ca", "ቻ"), ("cie", "ቼ"), ("c", "ች"), ("co", "ቾ"),
        ("ke", "ከ"), ("ku", "ኩ"), ("ki", "ኪ"), ("ka", "ካ"), ("kie", "ኬ"), ("k", "ክ"), ("ko", "ኮ"),
        ("Ke", "ኸ"), ("Ku", "ኹ"), ("Ki", "ኺ"), ("Ka", "ኻ"), ("Kie", "ኼ"), ("K", "ኽ"), ("Ko", "ኾ"),
        // Uppercase vowel keys work like lowercase ones (GFF behaviour)
        ("sA", "ሳ"), ("sE", "ሰ"), ("sI", "ሲ"), ("sO", "ሶ"), ("sU", "ሱ"),
        ("sIE", "ሴ"), ("siE", "ሴ"), ("sIe", "ሴ"),
        ("TA", "ጣ"), ("NE", "ኘ"), ("hO", "ሆ"), ("kU", "ኩ"),
        // Labiovelars
        ("kua", "ኳ"), ("bua", "ቧ"), ("mua", "ሟ"), ("gua", "ጓ"), ("qua", "ቋ"),
        ("huA", "ኋ"), ("kuA", "ኳ"),
        ("hue", "ኈ"), ("hua", "ኋ"), ("kue", "ኰ"), ("kui", "ኲ"), ("kuie", "ኴ"), ("huie", "ኌ"),
        // Lone vowels
        ("a", "አ"), ("u", "ኡ"), ("i", "ኢ"), ("e", "እ"), ("o", "ኦ"), ("ie", "ኤ"),
        // Punctuation and numerals
        (":", "፡"), ("::", "።"), (",", "፣"), (",,", "፥"), (";", "፤"),
        ("<", "‹"), ("<<", "«"), (">", "›"), (">>", "»"),
        ("#1", "፩"), ("#2", "፪"), ("#9", "፱"), ("#1#2#3", "፩፪፫"),
        ("_", "\u{135F}"),
        // Space ends a pending syllable
        ("selam ", "ሰላም "),
        ("selam::", "ሰላም።"),
    ];
    for (keys, expected) in cases {
        assert_eq!(&sera(keys), expected, "SERA keys {keys:?}");
    }
}

#[test]
fn power_geez_corpus() {
    let cases: &[(&str, &str)] = &[
        // Words from the worked comparison (docs/layout-research.md)
        ("slame", "ሰላም"),
        ("xmareNa", "አማርኛ"),
        ("kermete", "ክረምት"),
        ("Fome", "ጾም"),
        ("iteYoPeYa", "ኢትዮጵያ"),
        ("kW", "ኳ"),
        ("kWa", "ኳ"),
        ("Sero", "ሽሮ"),
        ("gizy", "ጊዜ"),
        ("crente", "ቸርነት"),
        ("TynaYeseTeleNe", "ጤናይስጥልኝ"),
        // Whole families (bare key = 1st order; 'e' = 6th order)
        ("h", "ሀ"), ("hu", "ሁ"), ("hi", "ሂ"), ("ha", "ሃ"), ("hy", "ሄ"), ("he", "ህ"), ("ho", "ሆ"),
        ("l", "ለ"), ("lu", "ሉ"), ("li", "ሊ"), ("la", "ላ"), ("ly", "ሌ"), ("le", "ል"), ("lo", "ሎ"),
        ("T", "ጠ"), ("Tu", "ጡ"), ("Ti", "ጢ"), ("Ta", "ጣ"), ("Ty", "ጤ"), ("Te", "ጥ"), ("To", "ጦ"),
        ("F", "ጸ"), ("Fu", "ጹ"), ("Fi", "ጺ"), ("Fa", "ጻ"), ("Fy", "ጼ"), ("Fe", "ጽ"), ("Fo", "ጾ"),
        ("S", "ሸ"), ("Su", "ሹ"), ("Si", "ሺ"), ("Sa", "ሻ"), ("Sy", "ሼ"), ("Se", "ሽ"), ("So", "ሾ"),
        ("c", "ቸ"), ("cu", "ቹ"), ("ci", "ቺ"), ("ca", "ቻ"), ("cy", "ቼ"), ("ce", "ች"), ("co", "ቾ"),
        ("N", "ኘ"), ("Nu", "ኙ"), ("Ni", "ኚ"), ("Na", "ኛ"), ("Ny", "ኜ"), ("Ne", "ኝ"), ("No", "ኞ"),
        // Lone vowels
        ("a", "ኣ"), ("u", "ኡ"), ("i", "ኢ"), ("e", "እ"), ("o", "ኦ"), ("x", "አ"),
        ("U", "ዑ"), ("I", "ዒ"), ("A", "ዓ"), ("E", "ዔ"), ("O", "ዖ"),
        // Diphthongs / labiovelars
        ("kW", "ኳ"), ("kWa", "ኳ"), ("kWu", "ኵ"), ("kWi", "ኲ"), ("kWy", "ኴ"), ("kWo", "ኰ"),
        ("lW", "ሏ"), ("mWa", "ሟ"), ("gWa", "ጓ"), ("bW", "ቧ"),
        // Bracket alternates from the source
        ("h[", "ኀ"), ("s[", "ሠ"), ("t[", "ጸ"), ("T[", "ፀ"),
        // Punctuation and numerals
        (":", "፡"), ("::", "፨"), (".", "።"), ("..", "."), (",", "፥"), (",,", "፣"), (";", "፤"),
        ("<", "<"), (">", ">"), ("<<", "«"), (">>", "»"),
        ("1*", "፩"), ("2*", "፪"), ("9*", "፱"), ("1*2*3*", "፩፪፫"),
        // Space ends a pending syllable
        ("slame ", "ሰላም "),
        ("slame.", "ሰላም።"),
    ];
    for (keys, expected) in cases {
        assert_eq!(&power(keys), expected, "Power Ge'ez keys {keys:?}");
    }
}

#[test]
fn real_words_from_layout_research() {
    // Keep in sync with docs/layout-research.md, section 3.
    let cases: &[(&str, &str, &str)] = &[
        ("ሰላም", "selam", "slame"),
        ("አማርኛ", "amarNa", "xmareNa"),
        ("ኢትዮጵያ", "ityoPya", "iteYoPeYa"),
        ("ክረምት", "kremt", "kermete"),
        ("ጾም", "Som", "Fome"),
        ("ጊዜ", "gizie", "gizy"),
        ("መጽሐፍ", "meSHef", "mFeHfe"),
        ("ቤት", "biet", "byte"),
        ("ውሃ", "wha", "weha"),
        ("እንጀራ", "enjera", "enejra"),
        ("ቡና", "buna", "buna"),
        ("አመሰግናለሁ", "amesegnalehu", "xmsgenalhu"),
        ("ጤና ይስጥልኝ", "Tiena ysTlN", "Tyna YeseTeleNe"),
        ("ደህና ሁን", "dehna hun", "dhena hune"),
    ];
    for (word, sera_keys, power_keys) in cases {
        assert_eq!(&sera(sera_keys), word, "SERA keys {sera_keys:?}");
        assert_eq!(&power(power_keys), word, "Power Ge'ez keys {power_keys:?}");
    }
}

#[test]
fn the_same_english_keys_give_different_amharic_in_each_mode() {
    // The single most important thing for the owner to see before choosing.
    assert_eq!(sera("selam"), "ሰላም");
    assert_eq!(power("selam"), "ስላመ");
    assert_eq!(sera("gizy"), "ጊዝይ");
    assert_eq!(power("gizy"), "ጊዜ");
}

#[test]
fn mid_word_correction_and_pending_fallback() {
    // In SERA, a pending vowel form resolves correctly when a consonant follows.
    assert_eq!(sera("selamta"), "ሰላምታ");
    assert_eq!(sera("kub"), "ኩብ");
    // In Power Ge'ez, a 6th-order 'e' then a normal consonant works too.
    assert_eq!(power("kermete"), "ክረምት");
    // Numbers without '#' / '*' stay as typed.
    assert_eq!(sera("12"), "12");
    assert_eq!(power("12"), "12");
}
