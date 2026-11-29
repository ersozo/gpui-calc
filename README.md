# GPUI Calculator

A small desktop calculator for macOS written in Rust with [GPUI](https://crates.io/crates/gpui), the GPU-accelerated UI framework behind the Zed editor.

## Features

- iOS-style keypad: `AC`/`C`, `±`, `%`, `÷ × − +`, `=`
- Desk-calculator behaviour: operations run left to right (`2 + 3 × 4 = 20`), and pressing `=` again repeats the last operation (`2 + 3 = = =` gives 11)
- `%` after `+` or `−` takes a percentage of the first number (`50 + 10 % =` gives 55)
- History line showing the pending operation (e.g. `12 +`), with the selected operator highlighted
- Results without float noise (`0.1 + 0.2` shows `0.3`), scientific notation for very large or tiny numbers, and a font that shrinks to fit long numbers
- Dividing by zero shows `Error`, and the next key you press starts fresh
- Full keyboard support

### Keyboard shortcuts

| Key | Action |
| --- | --- |
| `0`–`9`, `.` or `,` | Enter digits / decimal point |
| `+` `-` `*` (or `x`) `/` | Operators |
| `Enter` or `=` | Equals |
| `%` | Percent |
| `n` or `_` | Toggle sign (±) |
| `Backspace` / `Delete` | Delete last digit |
| `Esc` or `c` | Clear (`C`, then `AC`) |

## Requirements

- macOS
- Rust (stable)
- Xcode with the Metal toolchain, which GPUI needs to compile its shaders at build time:

  ```sh
  xcodebuild -downloadComponent MetalToolchain
  ```

  If you can't install it, enable GPUI's `runtime_shaders` feature in `Cargo.toml`
  (`gpui = { version = "0.2.2", features = ["runtime_shaders"] }`) so the shaders are compiled each time the app starts instead.

## Running

```sh
cargo run --release
```

## Tests

The calculator logic lives in `src/calc.rs`, separate from the UI, and has its own unit tests:

```sh
cargo test
```

## Installing as a macOS app

`bundle.sh` builds a proper `GPUI Calculator.app` (with a generated icon) and installs it into `~/Applications`:

```sh
./bundle.sh               # build and install
./bundle.sh --no-install  # build only, into target/bundle/
```

Then open it from Spotlight or Finder, right-click its Dock icon and choose **Options → Keep in Dock**. Run `./bundle.sh` again after code changes to update the installed app; the Dock entry keeps working.

The bundle is signed only for this Mac (ad-hoc), which is enough to run apps you built yourself. Distributing it to other Macs would require signing with a Developer ID and notarization.

## Project layout

```
src/main.rs               GPUI window, keypad and keyboard handling
src/calc.rs               Calculator engine and unit tests
bundle.sh                 Builds and installs the .app bundle
scripts/make_icon.swift   Draws the 1024×1024 app icon (used by bundle.sh)
```
