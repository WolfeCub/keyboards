# Keyboards

[RMK](https://rmk.rs) firmware for my split keyboards. Each board's keymap is rendered to
[GitHub Pages](https://wolfecub.github.io/keyboards/).

- [corne](boards/corne): Corne v4.1
- [liris60](boards/liris60): handwired Lily58/Iris hybrid

## Setup

- `nix develop` (or `direnv allow`) provides the Rust toolchain, `flip-link`, `picotool` and `rmkit`
- Builds need `rmkit`, which generates the Vial layout from `keyboard.toml`

## Layout

- `boards/<board>/`: one crate per board, with its `keyboard.toml`, binaries in `src/`, and a
  `.cargo/config.toml` that points rmk at that `keyboard.toml`
- `boards/build.rs` and `boards/memory.x`: shared by every board (all RP2040s)
- `tools/via`: `cargo bootsel` and `cargo reset-layout`
- `tools/layout`: `cargo layout` renders every board's keymap to `site/`
- The root `Cargo.toml` pins rmk and shares dependency versions, the edition and build profiles

## Flashing

Run these from the board's directory, e.g. `boards/liris60`. On every board the right half is the
central (on USB) and the left half is the peripheral.

- **Central:**
  ```sh
  cargo bootsel
  cargo run --release --bin central
  ```
- **Peripheral:** plug its own USB into the computer while holding its top outer key (or pressing its
  BOOT button, if it has one) to enter BOOTSEL, then run
  ```sh
  cargo run --release --bin peripheral
  ```
- Keymap changes only need the central reflashed; changes to `src/` or the peripheral's pins need both
- `cargo run` uses `picotool` to flash whichever board is in BOOTSEL

## `cargo bootsel`

Reboots the central into its bootloader (BOOTSEL) without touching the board.

- Sends Via's BootloaderJump command over USB (source in `tools/via`)
- Finds the board by the `vendor_id` and `product_id` in its `keyboard.toml`
- Only works on the central, since the peripheral has no USB interface of its own
- On macOS it may need Input Monitoring permission for your terminal

## `cargo reset-layout`

Clears Vial changes saved to the central's storage, so the keymap falls back to `keyboard.toml` on
its next boot.

- Sends Via's EepromReset command over USB; the central doesn't reboot on its own
- Only does anything with `[storage]` enabled. Every board has it off, so Vial changes already reset
  whenever the board loses power
