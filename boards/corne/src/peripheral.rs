#![no_main]
#![no_std]

mod rgb;

use rmk::macros::rmk_peripheral;

#[rmk_peripheral(id = 0)]
mod keyboard_peripheral {
    #[register_processor]
    fn rgb() -> crate::rgb::Rgb {
        crate::rgb::Rgb::new(p.PIO1, p.PIN_10, crate::rgb::Half::Left)
    }
}
