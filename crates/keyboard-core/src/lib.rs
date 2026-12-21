//! `keyboard-core` is the pure-Rust typing engine behind FidelKeys.
//!
//! It knows nothing about Windows, hooks, or UI. A [`Profile`] is a table of
//! "key sequence -> Unicode text" rules (derived from well-known Amharic
//! keyboard conventions); an [`Engine`] turns a stream of key presses into
//! committed Ethiopic text.
//!
//! # Example
//!
//! ```
//! use keyboard_core::{Engine, Key, Profile};
//!
//! let mut engine = Engine::new(Profile::sera_phonetic());
//! let mut out = String::new();
//! for ch in "selam".chars() {
//!     out.push_str(&engine.feed(Key::Char(ch)).text);
//! }
//! out.push_str(&engine.flush());
//! assert_eq!(out, "ሰላም");
//! ```

mod engine;
mod profile;

pub use engine::{Disposition, Engine, Key, Outcome};
pub use profile::{Profile, ProfileError};
