//! Reads the buttons and the knob and passes on what they mean.

use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant, Ticker};
use esp_hal::gpio::Input;
use log::{info, warn};
use on_air_core::input::{
    Buttons, DEFAULT_FLOOR, InputEvent, KNOB_INTERVAL_MS, Knob, POLL_INTERVAL_MS,
};

use crate::board;
use crate::watchdog;

/// The latest panel brightness, 0–255.
pub static BRIGHTNESS: Signal<CriticalSectionRawMutex, u8> = Signal::new();

/// Taps and holds, for the display task.
pub static EVENTS: Channel<CriticalSectionRawMutex, InputEvent, 8> = Channel::new();

/// Polls the buttons every [`POLL_INTERVAL_MS`] and reads the knob every
/// [`KNOB_INTERVAL_MS`]. The first knob reading is sent at once, so the
/// display starts at the knob's brightness.
#[embassy_executor::task]
pub async fn input_task(buttons: [Input<'static>; 4], mut knob: board::Knob) -> ! {
    let mut taps = Buttons::new();
    let mut brightness = Knob::new(DEFAULT_FLOOR);
    let mut ticker = Ticker::every(Duration::from_millis(POLL_INTERVAL_MS));
    let mut next_knob_read = 0;
    let watch = watchdog::watch("input", watchdog::FAST_TASK_MS);
    loop {
        watch.check_in();
        let now = Instant::now().as_millis();

        let pressed = buttons.each_ref().map(Input::is_low);
        taps.update(pressed, now, |event| {
            info!("input: {event:?}");
            if EVENTS.try_send(event).is_err() {
                warn!("input: display is behind; dropped {event:?}");
            }
        });

        if now >= next_knob_read {
            next_knob_read = now + KNOB_INTERVAL_MS;
            let raw = knob.adc.read_blocking(&mut knob.pin);
            if let Some(level) = brightness.update(raw) {
                BRIGHTNESS.signal(level);
            }
        }

        ticker.next().await;
    }
}
