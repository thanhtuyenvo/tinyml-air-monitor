#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
// Pull in the defmt-over-RTT transport and the panic handler. The `as _`
// imports register them without our code calling them directly.
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Bring up clocks, power, and the HAL. `p` owns every pin/peripheral.
    let p = embassy_stm32::init(Default::default());

    // LD2 on the Nucleo-F401RE is wired to PA5.
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);

    defmt::info!("air-monitor: blink start");

    loop {
        led.set_high();
        Timer::after_millis(1000).await;
        led.set_low();
        Timer::after_millis(1000).await;
    }
}
