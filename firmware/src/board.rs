//! The MatrixPortal S3's pins, in one place. From Adafruit's pinout.

use esp_hal::analog::adc::{Adc, AdcConfig, AdcPin, Attenuation};
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::peripherals::{ADC1, GPIO3, GPIO8, GPIO9, GPIO10, GPIO11};

/// The HUB75 connector's pins, as [`esp_hub75::Hub75Pins16`]. A macro
/// rather than a function so it can take just these pins out of
/// `peripherals` and leave the rest.
///
/// 64×64 panels use the E address line, which reaches the connector
/// through the board's address-E solder jumper.
#[macro_export]
macro_rules! panel_pins {
    ($peripherals:ident) => {{
        use esp_hal::gpio::Pin as _;
        esp_hub75::Hub75Pins16 {
            red1: $peripherals.GPIO42.degrade(),
            grn1: $peripherals.GPIO41.degrade(),
            blu1: $peripherals.GPIO40.degrade(),
            red2: $peripherals.GPIO38.degrade(),
            grn2: $peripherals.GPIO39.degrade(),
            blu2: $peripherals.GPIO37.degrade(),
            addr0: $peripherals.GPIO45.degrade(),
            addr1: $peripherals.GPIO36.degrade(),
            addr2: $peripherals.GPIO48.degrade(),
            addr3: $peripherals.GPIO35.degrade(),
            addr4: $peripherals.GPIO21.degrade(),
            blank: $peripherals.GPIO14.degrade(),
            clock: $peripherals.GPIO2.degrade(),
            latch: $peripherals.GPIO47.degrade(),
        }
    }};
}

/// The playback buttons, each wired from its pin to GND, so active low.
pub struct ButtonPins {
    /// A1.
    pub previous: GPIO3<'static>,
    /// A2.
    pub play_pause: GPIO9<'static>,
    /// A3.
    pub next: GPIO10<'static>,
    /// A4.
    pub mode: GPIO11<'static>,
}

/// The buttons with their pull-ups on, in [`on_air_core::input::Button`]
/// order.
pub fn buttons(pins: ButtonPins) -> [Input<'static>; 4] {
    let config = InputConfig::default().with_pull(Pull::Up);
    [
        Input::new(pins.play_pause, config),
        Input::new(pins.previous, config),
        Input::new(pins.next, config),
        Input::new(pins.mode, config),
    ]
}

/// The brightness knob: a 10 kΩ pot from 3V to GND, its wiper on RX.
/// RX is on ADC1, which still works while WiFi is on; ADC2 doesn't.
pub struct Knob {
    pub adc: Adc<'static, ADC1<'static>, esp_hal::Blocking>,
    pub pin: AdcPin<GPIO8<'static>, ADC1<'static>>,
}

pub fn knob(adc: ADC1<'static>, wiper: GPIO8<'static>) -> Knob {
    let mut config = AdcConfig::new();
    // The full 0–3.3 V range.
    let pin = config.enable_pin(wiper, Attenuation::_11dB);
    Knob {
        adc: Adc::new(adc, config),
        pin,
    }
}
