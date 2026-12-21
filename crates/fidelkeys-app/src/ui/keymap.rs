//! Builds the rows of the key-map browser from a loaded [`Profile`].
//!
//! Nothing is duplicated here: every character shown comes from the profile
//! tables that also drive typing, so the browser can never disagree with the
//! layout it describes.

use std::collections::BTreeMap;

use keyboard_core::Profile;

/// One base key (the first character of a rule) and every rule that starts
/// with it, e.g. `s` → `s` `se` `su` `si` `sa` `sie` `so`.
pub struct Group {
    pub key: char,
    /// `(key sequence, output)` sorted shortest first, then alphabetically.
    pub forms: Vec<(String, String)>,
}

pub fn groups(profile: &Profile) -> Vec<Group> {
    let mut map: BTreeMap<char, Vec<(String, String)>> = BTreeMap::new();
    for (sequence, output) in profile.rules() {
        if let Some(first) = sequence.chars().next() {
            map.entry(first)
                .or_default()
                .push((sequence.to_string(), output.to_string()));
        }
    }
    let mut groups: Vec<Group> = map
        .into_iter()
        .map(|(key, mut forms)| {
            forms.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
            Group { key, forms }
        })
        .collect();
    groups.sort_by_key(|group| rank(group.key));
    groups
}

fn rank(c: char) -> (u8, u32) {
    if c.is_ascii_lowercase() {
        (0, c as u32)
    } else if c.is_ascii_uppercase() {
        (1, c as u32)
    } else if c.is_ascii_digit() {
        (2, c as u32)
    } else {
        (3, c as u32)
    }
}

/// Case-insensitive filter over base key, sequences and outputs.
pub fn matches(group: &Group, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    if group.key.to_lowercase().to_string().contains(&query) {
        return true;
    }
    group.forms.iter().any(|(seq, out)| {
        seq.to_lowercase().contains(&query) || out.to_lowercase().contains(&query)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sera_has_an_s_family_with_all_orders() {
        let groups = groups(&Profile::sera_phonetic());
        let s = groups.iter().find(|g| g.key == 's').expect("s group");
        assert_eq!(s.forms[0], ("s".to_string(), "ስ".to_string()));
        let outputs: Vec<&str> = s.forms.iter().map(|(_, out)| out.as_str()).collect();
        assert!(outputs.contains(&"ሰ"));
        assert!(outputs.contains(&"ሳ"));
        // Lowercase letters come before uppercase and punctuation.
        let first_upper = groups.iter().position(|g| g.key.is_ascii_uppercase());
        let last_lower = groups.iter().rposition(|g| g.key.is_ascii_lowercase());
        assert!(first_upper.unwrap() > last_lower.unwrap());
    }

    #[test]
    fn search_matches_keys_sequences_and_outputs() {
        let groups = groups(&Profile::sera_phonetic());
        let s = groups.iter().find(|g| g.key == 's').unwrap();
        assert!(matches(s, ""));
        assert!(matches(s, "se"));
        assert!(matches(s, "ሰ"));
        assert!(!matches(s, "zzz"));
    }

    #[test]
    fn power_geez_contains_its_ancient_alternates() {
        let groups = groups(&Profile::power_geez());
        let h = groups.iter().find(|g| g.key == 'h').unwrap();
        assert!(h.forms.iter().any(|(seq, out)| seq == "h[" && out == "ኀ"));
    }
}
