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
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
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

    // D0/D1 on the XIAO ESP32-S3 are GPIO1/GPIO2; high switches the COB board's MOSFET on.
    let mut strips = [
        Output::new(peripherals.GPIO1, Level::Low, OutputConfig::default()),
        Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default()),
    ];

    // esp_hal::delay is unstable in esp-hal 1.3; busy-wait on the stable clock instead.
    let delay_millis = |ms| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {}
    };

    // The TTP223-B outputs high while touched. On the Grove I2C port its signal
    // wire lands on SCL: D5, GPIO6.
    let touch = Input::new(peripherals.GPIO6, InputConfig::default());

    let mut last = Level::Low;
    loop {
        let level = touch.level();
        // Toggle on press only, so one tap = one switch, however long the finger stays.
        if level == Level::High && last == Level::Low {
            for strip in &mut strips {
                strip.toggle();
            }
            info!("lamp {}", if strips[0].is_set_high() { "on" } else { "off" });
        }
        last = level;
        delay_millis(20);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.3.0/examples
}
