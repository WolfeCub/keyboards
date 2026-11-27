<h1 align="center">
  liris60
</h1>

<p align="center">
  <img width="2499" height="1182" alt="image" src="https://github.com/user-attachments/assets/1fb32279-c6e6-4154-87f6-d7805f7dd49b" />
</p>

A handwired split keyboard running [RMK](https://rmk.rs).

- Lily58/Iris hybrid that merges their thumb clusters, designed with [Cosmos](https://ryanis.cool/cosmos)
- Two Waveshare RP2040-Zeros, one per half
- The right half is the central: it connects over USB and talks to the left half over UART through a TRRS cable
- Wiring, layers and the keymap are all in `keyboard.toml`
- To enter BOOTSEL by hand, hold a half's top outer key while plugging it in, or press its BOOT button

See the [root README](../../README.md) for setup and flashing.
