use crate::profile::Profile;

/// One key press, already reduced to what the engine needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A printable character with Shift already applied (`'S'` vs `'s'`).
    Char(char),
    Space,
    Enter,
    Tab,
    Backspace,
    Escape,
}

/// What the frontend should do with the physical key after feeding it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    /// Do not let the original key reach the application.
    Swallowed,
    /// Let the original key proceed normally (after inserting `text`, if any).
    PassThrough,
}

/// Result of feeding one key to the engine.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    /// Unicode text the frontend must insert now (possibly empty).
    pub text: String,
    /// Whether the original key should be swallowed or passed through.
    pub disposition: Disposition,
}

impl Default for Disposition {
    fn default() -> Self {
        Disposition::Swallowed
    }
}

impl Outcome {
    fn swallow(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            disposition: Disposition::Swallowed,
        }
    }

    fn pass(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            disposition: Disposition::PassThrough,
        }
    }
}

/// Sequence engine: buffers the shortest unambiguous key prefix and commits
/// completed Ethiopic text as soon as it is certain.
///
/// The engine never emits provisional characters that would later need to be
/// deleted, so it cannot corrupt undo history or autocomplete in the target
/// application. A consonant at the end of a word becomes visible when the next
/// key (space, punctuation, navigation, ...) arrives.
#[derive(Debug, Clone)]
pub struct Engine {
    profile: Profile,
    pending: String,
}

impl Engine {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            pending: String::new(),
        }
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Keys typed so far that are waiting for the next key to disambiguate.
    pub fn pending(&self) -> &str {
        &self.pending
    }

    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Commit whatever is pending using the longest matching rule and clear
    /// the buffer. Returns the text to insert (empty if nothing was pending).
    ///
    /// Call this before letting a modifier shortcut, mouse click, or other
    /// out-of-band event take over.
    pub fn flush(&mut self) -> String {
        if self.pending.is_empty() {
            return String::new();
        }
        let out = self.profile.fallback(&self.pending);
        self.pending.clear();
        out
    }

    /// Drop the pending keys without producing any text.
    pub fn cancel(&mut self) {
        self.pending.clear();
    }

    /// Feed one key press and get back what to insert and whether to swallow
    /// the key.
    pub fn feed(&mut self, key: Key) -> Outcome {
        match key {
            Key::Char(c) => self.feed_char(c),
            // Word/sentence boundaries finish the pending syllable, then the
            // key itself goes through untouched.
            Key::Space | Key::Enter | Key::Tab => Outcome::pass(self.flush()),
            Key::Escape => {
                if self.pending.is_empty() {
                    Outcome::pass("")
                } else {
                    self.cancel();
                    Outcome::swallow("")
                }
            }
            Key::Backspace => {
                if self.pending.pop().is_some() {
                    // Backspace edits the pending keys, never the document.
                    let tail = if !self.pending.is_empty() && !self.profile.has_longer(&self.pending) {
                        self.flush()
                    } else {
                        String::new()
                    };
                    Outcome::swallow(tail)
                } else {
                    Outcome::pass("")
                }
            }
        }
    }

    fn feed_char(&mut self, first: char) -> Outcome {
        let mut emitted = String::new();
        let mut ch = first;
        loop {
            let mut candidate = self.pending.clone();
            candidate.push(ch);

            let exact = self.profile.value(&candidate).map(str::to_owned);
            let longer = self.profile.has_longer(&candidate);

            if longer {
                // Ambiguous so far: wait for the next key.
                self.pending = candidate;
                return Outcome::swallow(emitted);
            }
            if let Some(value) = exact {
                // Complete and cannot be extended: commit right away.
                emitted.push_str(&value);
                self.pending.clear();
                return Outcome::swallow(emitted);
            }
            if self.pending.is_empty() {
                // Not part of the layout: keep the character as typed.
                emitted.push(ch);
                return Outcome::swallow(emitted);
            }
            // The pending keys cannot be extended by this character: commit
            // their best value, then reprocess the character from the start.
            emitted.push_str(&self.profile.fallback(&self.pending));
            self.pending.clear();
            ch = first;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_str(engine: &mut Engine, text: &str) -> String {
        let mut out = String::new();
        for ch in text.chars() {
            let outcome = engine.feed(Key::Char(ch));
            out.push_str(&outcome.text);
        }
        out
    }

    fn type_sera(text: &str) -> String {
        let mut engine = Engine::new(Profile::sera_phonetic());
        let mut out = String::new();
        for ch in text.chars() {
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

    #[test]
    fn waits_while_a_sequence_is_ambiguous_then_commits() {
        let mut engine = Engine::new(Profile::sera_phonetic());
        // 's' alone emits nothing yet: it could become se/su/si/sa/so/sie.
        let first = engine.feed(Key::Char('s'));
        assert_eq!(first.text, "");
        assert_eq!(first.disposition, Disposition::Swallowed);
        assert_eq!(engine.pending(), "s");

        // 'e' completes the syllable and commits immediately.
        let second = engine.feed(Key::Char('e'));
        assert_eq!(second.text, "ሰ");
        assert!(!engine.is_pending());
    }

    #[test]
    fn space_flushes_pending_syllable_then_passes_through() {
        let mut engine = Engine::new(Profile::sera_phonetic());
        feed_str(&mut engine, "selam");
        let outcome = engine.feed(Key::Space);
        assert_eq!(outcome.text, "ም");
        assert_eq!(outcome.disposition, Disposition::PassThrough);
        assert!(!engine.is_pending());
    }

    #[test]
    fn backspace_edits_pending_keys_not_the_document() {
        let mut engine = Engine::new(Profile::sera_phonetic());
        feed_str(&mut engine, "si");
        assert_eq!(engine.pending(), "si");

        let bs = engine.feed(Key::Backspace);
        assert_eq!(bs.text, "");
        assert_eq!(bs.disposition, Disposition::Swallowed);
        assert_eq!(engine.pending(), "s");

        // With nothing pending, Backspace belongs to the application.
        engine.feed(Key::Backspace);
        let bs2 = engine.feed(Key::Backspace);
        assert_eq!(bs2.disposition, Disposition::PassThrough);
    }

    #[test]
    fn escape_cancels_pending_without_output() {
        let mut engine = Engine::new(Profile::power_geez());
        feed_str(&mut engine, "k");
        let esc = engine.feed(Key::Escape);
        assert_eq!(esc.text, "");
        assert_eq!(esc.disposition, Disposition::Swallowed);
        assert!(!engine.is_pending());

        let esc_again = engine.feed(Key::Escape);
        assert_eq!(esc_again.disposition, Disposition::PassThrough);
    }

    #[test]
    fn flush_is_idempotent_and_empty_when_nothing_pending() {
        let mut engine = Engine::new(Profile::sera_phonetic());
        assert_eq!(engine.flush(), "");
        feed_str(&mut engine, "s");
        assert_eq!(engine.flush(), "ስ");
        assert_eq!(engine.flush(), "");
    }

    #[test]
    fn unknown_characters_pass_through_literally() {
        assert_eq!(type_sera("s!"), "ስ!");
        assert_eq!(type_sera("123"), "123");
        assert_eq!(type_sera("ሰ"), "ሰ");
    }

    #[test]
    fn pending_chain_resolves_with_longest_prefix_fallback() {
        // "kua" -> ኳ (labiovelar); "kub" -> ኩ + ብ (the pending "ku" commits when 'b' arrives)
        assert_eq!(type_sera("kua"), "ኳ");
        assert_eq!(type_sera("kub"), "ኩብ");
    }
}
