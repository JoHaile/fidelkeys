# Contributing to FidelKeys

Thanks for wanting to help! FidelKeys is a small native Rust project, and
issues, bug reports and pull requests are all welcome.

## Ground rules

- **No network calls, ever.** No telemetry, update checks, crash reporting or
  analytics. The release build must not contain networking code.
- **Never log or store typed text.** Settings hold only the documented keys
  (see `docs/layout-spec.md` §5). Do not add new persisted keys without
  updating the spec and the settings tests together.
- **Keep dependencies minimal.** `keyboard-core` has no third-party
  dependencies. `fidelkeys-app` uses the `windows` crate pinned to `=0.58.0`
  and nothing else unless it is discussed in an issue first.
- **Mappings are frozen in `docs/layout-spec.md`.** Never change a mapping
  without updating the generator (`tools/derive-profiles.mjs`), the TSV
  profiles, the golden corpus (`crates/keyboard-core/tests/corpus.rs`) and the
  spec together.
- **No new balloon on panel open/minimize.** Necessary UI guidance belongs in
  the panel itself; only the optional `notify_on_switch` balloon fires from a
  mode switch.

## Build and test

You need Rust (`rustup`) and either the MSVC build tools or the GNU toolchain
(`stable-x86_64-pc-windows-gnu`). From the repository root in PowerShell:

```powershell
cargo test --workspace
cargo build --release --workspace
powershell -ExecutionPolicy Bypass -File tools\build-release.ps1
```

`tools\build-release.ps1` needs Python 3 to embed the icon and version
resource. It produces `dist\FidelKeys.exe` and `dist\SHA256SUMS.txt`.

Manual checks after UI, hook or tray changes are listed in
[`docs/manual-testing.md`](docs/manual-testing.md).

## Pull requests

1. Keep changes focused and explain what problem they solve.
2. Add or update unit tests for pure logic (`session.rs`, `policy.rs`,
   `settings.rs`, `hotkey.rs`, `trayclick.rs`, `keymap.rs`, preview/recorder
   state) and the golden corpus for anything layout-related.
3. Run `cargo test --workspace` before opening the PR.
4. Update `README.md` and the relevant doc in `docs/` when behaviour changes.
5. Be honest about what you could and could not verify on real Windows.

## Reporting security issues

Please use GitHub's private vulnerability reporting on the repository rather
than opening a public issue for anything that could put users at risk.

## License

By contributing, you agree that your contributions are licensed under the MIT
License (see `LICENSE`).
