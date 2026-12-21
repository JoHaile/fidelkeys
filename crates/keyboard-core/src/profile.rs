use std::collections::HashMap;
use std::fmt;

/// A key-sequence table for one input convention.
///
/// Every rule maps a short ASCII key sequence (for example `se` or `kWa`) to
/// the Unicode text it produces. A sequence that is a proper prefix of another
/// rule (for example `s` when `se`, `su`, ... exist) is "pending" until the
/// next key decides how it resolves.
#[derive(Debug, Clone)]
pub struct Profile {
    name: String,
    rules: HashMap<String, String>,
    /// Rule keys, kept separate so prefix queries do not allocate.
    keys: Vec<String>,
}

/// A problem found while loading a profile file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "profile line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ProfileError {}

impl Profile {
    /// Parse a profile in tab-separated form.
    ///
    /// Rules look like `keys<TAB>output`. Blank lines and lines starting with
    /// `//` are ignored. Keys must be printable ASCII without whitespace;
    /// outputs must be non-empty.
    pub fn parse(name: &str, text: &str) -> Result<Self, ProfileError> {
        let mut rules = HashMap::new();
        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() || line.trim_start().starts_with("//") {
                continue;
            }
            let Some((keys, value)) = line.split_once('\t') else {
                return Err(ProfileError {
                    line: line_no,
                    message: "expected: keys<TAB>output".into(),
                });
            };
            if keys.is_empty() || !keys.chars().all(|c| c.is_ascii_graphic()) {
                return Err(ProfileError {
                    line: line_no,
                    message: format!("invalid key sequence {keys:?}"),
                });
            }
            if value.is_empty() {
                return Err(ProfileError {
                    line: line_no,
                    message: format!("empty output for {keys:?}"),
                });
            }
            if rules.insert(keys.to_string(), value.to_string()).is_some() {
                return Err(ProfileError {
                    line: line_no,
                    message: format!("duplicate rule for {keys:?}"),
                });
            }
        }
        if rules.is_empty() {
            return Err(ProfileError {
                line: 1,
                message: "profile has no rules".into(),
            });
        }
        let keys = rules.keys().cloned().collect();
        Ok(Self {
            name: name.to_string(),
            rules,
            keys,
        })
    }

    /// The two candidate conventions shipped with FidelKeys.
    pub fn sera_phonetic() -> Self {
        Self::parse("sera_phonetic", include_str!("../profiles/sera_phonetic.tsv"))
            .expect("built-in SERA profile must be valid")
    }

    pub fn power_geez() -> Self {
        Self::parse("power_geez", include_str!("../profiles/power_geez.tsv"))
            .expect("built-in Power Ge'ez profile must be valid")
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Every rule as a `(keys, output)` pair, in arbitrary order. Used by the
    /// control panel's key-map browser so it reads the same tables typing uses.
    pub fn rules(&self) -> impl Iterator<Item = (&str, &str)> {
        self.rules.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Output for an exact key sequence, if it is a rule of its own.
    pub fn value(&self, keys: &str) -> Option<&str> {
        self.rules.get(keys).map(String::as_str)
    }

    /// True when some rule is strictly longer than `keys` and starts with it.
    pub fn has_longer(&self, keys: &str) -> bool {
        self.keys
            .iter()
            .any(|k| k.len() > keys.len() && k.starts_with(keys))
    }

    /// Resolve a pending sequence that can no longer be extended.
    ///
    /// Uses the longest pending prefix that is a complete rule; any remaining
    /// characters are kept literally. If nothing matches, the raw keys are
    /// returned unchanged so user input is never lost.
    pub(crate) fn fallback(&self, pending: &str) -> String {
        for split in (1..=pending.len()).rev() {
            let head = &pending[..split];
            if let Some(value) = self.value(head) {
                let mut out = String::with_capacity(value.len() + pending.len() - split);
                out.push_str(value);
                out.push_str(&pending[split..]);
                return out;
            }
        }
        pending.to_string()
    }
}
