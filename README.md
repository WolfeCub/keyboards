# Keyboards

[RMK](https://rmk.rs) firmware for my split keyboards. Each board's keymap is rendered to the GitHub Pages site.

- [liris60](boards/liris60): handwired Lily58/Iris hybrid

## Setup

- `nix develop` (or `direnv allow`) provides the Rust toolchain, `flip-link`, `picotool` and `rmkit`
- Builds need `rmkit`, which generates the Vial layout from `keyboard.toml`

## Layout

- `boards/<board>/`: one crate per board, with its `keyboard.toml`, `memory.x` and binaries
- `tools/via`: `cargo bootsel` and `cargo reset-layout`
- `tools/layout`: `cargo layout` renders every board's keymap to `site/`
- The rmk version and build profiles are shared in the root `Cargo.toml`

## Flashing

Run these from the board's directory, e.g. `boards/liris60`. Its `.cargo/config.toml` points rmk at that
board's `keyboard.toml`. Each board's README says which half is the central and how to enter BOOTSEL by hand.

- **Central:**
  ```sh
  cargo bootsel
  cargo run --release --bin central
  ```
- **Peripheral:** put it in BOOTSEL by hand, then run
  ```sh
  cargo run --release --bin peripheral
  ```
- Keymap changes only need the central reflashed
- `cargo run` uses `picotool` to flash whichever board is in BOOTSEL

## `cargo bootsel`

Reboots the central into its bootloader (BOOTSEL) without touching the board.

- Sends Via's BootloaderJump command over USB (source in `tools/via`)
- Finds the board by the `vendor_id` and `product_id` in its `keyboard.toml`
- Only works on the central, since the peripheral has no USB interface of its own
- On macOS it may need Input Monitoring permission for your terminal

## `cargo reset-layout`

Wipes any stored Vial changes. The keymap falls back to `keyboard.toml`.

- Sends Via's EepromReset command over USB, then the central reboots
