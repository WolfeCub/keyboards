#![no_main]
#![no_std]

mod rgb;

use rmk::macros::rmk_central;

#[rmk_central]
mod keyboard_central {
    #[register_processor]
    fn rgb() -> crate::rgb::Rgb {
        crate::rgb::Rgb::new(p.PIO1, p.PIN_10, crate::rgb::Half::Right)
    }
}
