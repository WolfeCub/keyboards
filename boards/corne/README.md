# corne

A [Corne v4.1](https://github.com/foostan/crkbd) (standard, 46 keys) running [RMK](https://rmk.rs).

- An RP2040 on each half; every key has its own pin, taken from QMK's `crkbd/rev4_1`
- The halves talk over a single wire (GP12, half-duplex)
- Layers and the keymap are in `keyboard.toml`
- The LEDs show the layer (`src/rgb.rs`): a rainbow on the base and Shift layers, one colour on the
  others, and off while the computer sleeps
- OLEDs and encoders aren't set up

See the [root README](../../README.md) for setup and flashing.
