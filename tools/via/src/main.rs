//! Send Via commands to the central half of the board in the current directory.
//! The peripheral has no USB interface; use its bootmagic key instead.

use std::str::FromStr;

use hidapi::HidApi;
use rmk_config::KeyboardTomlConfig;
use rmk_types::protocol::vial::{VIAL_EP_SIZE, ViaCommand};

// Via's raw HID interface, only defined inline in rmk's report descriptor:
// https://docs.rs/crate/rmk/0.9.0/source/src/hid.rs#48
const VIA_USAGE_PAGE: u16 = 0xff60;
const VIA_USAGE: u16 = 0x61;

const USAGE: &str = "expected bootsel or reset";

enum Command {
    /// Reboot into BOOTSEL.
    Bootsel,
    /// Wipe storage; the board reboots and reloads the keymap from keyboard.toml.
    Reset,
}

impl FromStr for Command {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bootsel" => Ok(Self::Bootsel),
            "reset" => Ok(Self::Reset),
            _ => Err(format!("unknown command {s:?}, {USAGE}")),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command: Command = std::env::args().nth(1).ok_or(USAGE)?.parse()?;
    let (via_command, message) = match command {
        Command::Bootsel => (ViaCommand::BootloaderJump, "rebooting into BOOTSEL"),
        Command::Reset => (ViaCommand::EepromReset, "wiping storage, the keymap reloads from keyboard.toml"),
    };

    // Set by the board's .cargo/config.toml.
    let path = std::env::var("KEYBOARD_TOML_PATH").map_err(|_| "run from a board directory")?;
    let identity = KeyboardTomlConfig::new_from_toml_path(&path).identity()?;

    let api = HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| {
            d.vendor_id() == identity.vendor_id
                && d.product_id() == identity.product_id
                && d.usage_page() == VIA_USAGE_PAGE
                && d.usage() == VIA_USAGE
        })
        .ok_or_else(|| format!("{} not connected over USB", identity.name))?;
    // Report ID 0, then the Via report.
    let mut report = [0u8; 1 + VIAL_EP_SIZE];
    report[1] = via_command as u8;
    info.open_device(&api)?.write(&report)?;
    println!("{message}");
    Ok(())
}
