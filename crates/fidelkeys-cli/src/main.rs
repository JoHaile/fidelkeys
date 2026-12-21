//! Tiny command-line demo for the FidelKeys engine.
//!
//! ```text
//! fidelkeys-cli sera selam            -> ሰላም
//! fidelkeys-cli power slame           -> ሰላም
//! fidelkeys-cli sera --codepoints selam
//! ```
//!
//! With no text argument it reads keystrokes from standard input.

use std::io::{Read, Write};
use std::process::ExitCode;

use keyboard_core::{Engine, Key, Profile};

const USAGE: &str = "\
usage: fidelkeys-cli <sera|power> [--codepoints] [text]

  sera        SERA phonetic convention (type as you hear: selam -> ሰላም)
  power       Power Ge'ez original convention (slame -> ሰላም)
  --codepoints  print U+XXXX code points instead of the text

If text is omitted, keystrokes are read from standard input.";

/// Ask the Windows console to print UTF-8, so Ethiopic text shows correctly
/// without the user having to run `chcp 65001` first.
#[cfg(windows)]
fn use_utf8_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleOutputCP(code_page: u32) -> i32;
    }
    // SAFETY: SetConsoleOutputCP has no pointer arguments and no side effects
    // beyond the current console's output code page.
    unsafe {
        SetConsoleOutputCP(65001);
    }
}

#[cfg(not(windows))]
fn use_utf8_console() {}

fn main() -> ExitCode {
    use_utf8_console();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut codepoints = false;
    let mut rest: Vec<String> = Vec::new();
    for arg in args {
        if arg == "--codepoints" {
            codepoints = true;
        } else if arg == "-h" || arg == "--help" {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        } else {
            rest.push(arg);
        }
    }

    let Some(mode) = rest.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let profile = match mode.to_ascii_lowercase().as_str() {
        "sera" | "sera_phonetic" => Profile::sera_phonetic(),
        "power" | "power_geez" => Profile::power_geez(),
        other => {
            eprintln!("unknown profile {other:?}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let input = if rest.len() > 1 {
        rest[1..].join(" ")
    } else {
        let mut buf = String::new();
        if let Err(err) = std::io::stdin().read_to_string(&mut buf) {
            eprintln!("could not read standard input: {err}");
            return ExitCode::FAILURE;
        }
        buf
    };

    let converted = convert(profile, &input);
    let rendered = if codepoints {
        converted
            .chars()
            .map(|c| format!("U+{:04X}", c as u32))
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        converted
    };

    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "{rendered}").is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Feed text through the engine the way the Windows frontend will.
fn convert(profile: Profile, input: &str) -> String {
    let mut engine = Engine::new(profile);
    let mut out = String::new();
    for ch in input.chars() {
        match ch {
            '\r' => {}
            '\n' => {
                out.push_str(&engine.flush());
                out.push('\n');
            }
            ' ' => {
                out.push_str(&engine.feed(Key::Space).text);
                out.push(' ');
            }
            '\t' => {
                out.push_str(&engine.feed(Key::Tab).text);
                out.push('\t');
            }
            other => out.push_str(&engine.feed(Key::Char(other)).text),
        }
    }
    out.push_str(&engine.flush());
    out
}
