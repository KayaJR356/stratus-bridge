# Contributing

**English** · [Türkçe](GELISTIRME.md)

## Building

You need Rust 1.97.1 and MinGW-w64.

```
rustup target add x86_64-pc-windows-gnu
cargo test
cargo build --release --target x86_64-pc-windows-gnu
python3 araclar/denetle.py target/x86_64-pc-windows-gnu/release/stratus-bridge.exe
```

With the MinGW in Ubuntu, newer Rust versions can produce an exe that crashes at startup. The last command catches this.

On Linux, `cargo run` only opens a preview of the interface.

## Interface text

Text is written in Turkish in the source and wrapped in `tr()`. Use `trf()` for text with values filled in (`{}`). The English text is in the table in `src/i18n.rs`. `cargo test` fails if wrapped text has no translation. It can miss unwrapped text that has no Turkish letters, so always wrap it.

## Publishing a new version

1. On a new branch, raise the version in `Cargo.toml` and run `cargo check` to update `Cargo.lock`.
2. Add the release notes in both languages: Turkish in `notlar/v1.2.3.md`, English in `notlar/en/v1.2.3.md`. Both are required. Lines starting with `- ` also appear in the app's What's new card, shown after an update.
3. Open a pull request to the main branch.
4. When it is merged, GitHub builds the exe, test-starts it on real Windows and puts it on Releases. The release page shows the English notes first, then the Turkish ones.

A published version goes to everyone who has automatic updates on. If the version has not changed, nothing is published.

## Files

| File | Purpose |
|---|---|
| `src/hid.rs`, `src/map.rs` | Read the controller and convert its report to the Xbox layout |
| `src/worker.rs` | The loop between the controller and the virtual controller |
| `src/hidhide.rs`, `src/driver.rs` | Hiding the real controller and driver setup |
| `src/watch.rs`, `src/chord.rs` | Game in front, battery, notifications and Home shortcuts |
| `src/update.rs`, `src/release.rs`, `src/instance.rs` | Updates and running as a single copy |
| `src/gui.rs`, `src/tray.rs` | Window and tray icon |
| `src/i18n.rs` | Interface language and English text |

`vendor/eframe` is a copy of [eframe](https://github.com/emilk/egui) 0.31.1 with one line changed for its waiting behavior (MIT or Apache-2.0).
