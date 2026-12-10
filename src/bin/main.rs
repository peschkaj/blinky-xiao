#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use log::info;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 1.4.0
    // generator parameters: -o esp32s3 -o esp-backtrace -o log

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut led = Output::new(peripherals.GPIO21, Level::Low, OutputConfig::default());
    // D0 on the XIAO ESP32-S3 is GPIO1; high switches the COB board's MOSFET on.
    let mut strip = Output::new(peripherals.GPIO1, Level::Low, OutputConfig::default());
    
    // esp_hal::delay is unstable in esp-hal 1.3; busy-wait on the stable clock instead.
    let delay_millis = |ms| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {}
    };

    info!("hello?");
    
    loop {
        info!("Hello, now I sleep");
        delay_millis(500);

        info!("blink LED");
        // blink the light because we know that's going to work now...
        led.toggle();

        // If the LED is on, the strip should be off
        info!("flash strip");
        strip.toggle();

        delay_millis(500);       
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.3.0/examples
}
