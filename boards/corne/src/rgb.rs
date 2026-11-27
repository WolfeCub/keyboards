//! Lights each half's WS2812 LEDs per layer: a rainbow across the board, or one colour.
//! Off while the computer sleeps (USB suspended).

use embassy_rp::peripherals::{PIN_10, PIO1};
use embassy_rp::pio::program::pio_file;
use embassy_rp::pio::{Config, Direction, FifoJoin, InterruptHandler, Pio, ShiftConfig, ShiftDirection, StateMachine};
use embassy_rp::pio_programs::clock_divider::calculate_pio_clock_divider;
use embassy_rp::{Peri, bind_interrupts};
use embassy_time::Timer;
use rmk::event::{ConnectionStatusChangeEvent, LayerChangeEvent};
use rmk::macros::processor;
use rmk::types::connection::UsbState;
use smart_leds::RGB8;
use smart_leds::hsv::{Hsv, hsv2rgb};

#[derive(Clone, Copy)]
enum Lights {
    Off,
    /// Hue follows each LED's position, left to right.
    Rainbow,
    Solid(RGB8),
}

/// Per layer. QMK caps brightness at 50.
const LAYERS: [Lights; 5] = [
    Lights::Rainbow,                     // Dvorak
    Lights::Rainbow,                     // Shift
    Lights::Solid(RGB8::new(30, 0, 30)), // Symbols
    Lights::Solid(RGB8::new(0, 0, 40)),  // Lower
    Lights::Solid(RGB8::new(0, 40, 0)),  // Raise
];

const BRIGHTNESS: u8 = 40;

/// Left half LED positions in chain order, 0 (left edge) to 224 (right edge), from QMK's crkbd
/// rgb_matrix layout. The right half mirrors them.
const LEFT_X: [u8; 23] = [95, 85, 85, 85, 68, 68, 68, 80, 60, 50, 50, 50, 33, 33, 33, 16, 16, 16, 0, 0, 0, 103, 103];

// Each binary builds one half.
#[allow(dead_code)]
pub enum Half {
    Left,
    Right,
}

// PIO0 runs the split link.
bind_interrupts!(struct Irqs {
    PIO1_IRQ_0 => InterruptHandler<PIO1>;
});

#[processor(subscribe = [LayerChangeEvent, ConnectionStatusChangeEvent])]
pub struct Rgb {
    sm: StateMachine<'static, PIO1, 0>,
    /// Rainbow hue per LED: its position across the board.
    hues: [u8; 23],
    layer: u8,
    suspended: bool,
}

impl Rgb {
    /// Not embassy's ws2812 driver: it needs a DMA interrupt, which RMK leaves unbound on the peripheral.
    pub fn new(pio: Peri<'static, PIO1>, pin: Peri<'static, PIN_10>, half: Half) -> Self {
        let Pio { mut common, mut sm0, .. } = Pio::new(pio, Irqs);
        let program = pio_file!("src/ws2812.pio");
        let pin = common.make_pio_pin(pin);
        let mut cfg = Config::default();
        cfg.use_program(&common.load_program(&program.program), &[&pin]);
        // 800 kHz bits at 10 cycles each.
        cfg.clock_divider = calculate_pio_clock_divider(800_000 * 10);
        cfg.fifo_join = FifoJoin::TxOnly;
        cfg.shift_out = ShiftConfig {
            auto_fill: true,
            threshold: 24,
            direction: ShiftDirection::Left,
        };
        sm0.set_config(&cfg);
        sm0.set_pin_dirs(Direction::Out, &[&pin]);
        sm0.set_enable(true);

        // Dark until USB comes up (central) or the link connects (peripheral), which both send a
        // connection status.
        Self {
            sm: sm0,
            hues: LEFT_X.map(|x| match half {
                Half::Left => x,
                Half::Right => 224 - x,
            }),
            layer: 0,
            suspended: false,
        }
    }

    async fn on_layer_change_event(&mut self, event: LayerChangeEvent) {
        self.layer = event.0;
        self.draw().await;
    }

    async fn on_connection_status_change_event(&mut self, event: ConnectionStatusChangeEvent) {
        self.suspended = event.0.usb == UsbState::Suspended;
        self.draw().await;
    }

    async fn draw(&mut self) {
        let lights = if self.suspended {
            Lights::Off
        } else {
            LAYERS.get(self.layer as usize).copied().unwrap_or(Lights::Off)
        };
        // Push the whole frame without yielding: if another task stalls us long enough to drain the
        // 8-word FIFO, the LEDs latch mid-frame and the rest restarts from the first LED.
        for word in self.frame(lights) {
            while !self.sm.tx().try_push(word) {}
        }
        // Let the FIFO drain (8 × 30 µs) and the LEDs latch (≥ 280 µs) before the next frame.
        Timer::after_micros(600).await;
    }

    /// One FIFO word per LED, in chain order.
    fn frame(&self, lights: Lights) -> impl Iterator<Item = u32> + use<> {
        self.hues.into_iter().map(move |hue| {
            let color = match lights {
                Lights::Off => RGB8::default(),
                Lights::Rainbow => hsv2rgb(Hsv {
                    hue,
                    sat: 255,
                    val: BRIGHTNESS,
                }),
                Lights::Solid(color) => color,
            };
            // GRB in the top 24 bits.
            (u32::from(color.g) << 24) | (u32::from(color.r) << 16) | (u32::from(color.b) << 8)
        })
    }
}
