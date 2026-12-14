#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, Ordering};

use critical_section::Mutex;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Event, Input, InputConfig, Io, Level, Output, OutputConfig, Pull};
use esp_hal::interrupt::{ElevatedRunLevel, RunLevel, wait_for_interrupt};
use esp_hal::{handler, main, ram};
use log::info;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

// The handler needs the pin to clear its interrupt; main only needs to know a tap happened.
static TOUCH: Mutex<RefCell<Option<Input>>> = Mutex::new(RefCell::new(None));
static TAPPED: AtomicBool = AtomicBool::new(false);

#[handler]
#[ram]
fn on_touch() {
    critical_section::with(|cs| {
        if let Some(touch) = TOUCH.borrow_ref_mut(cs).as_mut()
            && touch.is_interrupt_set()
        {
            touch.clear_interrupt();
            TAPPED.store(true, Ordering::Release);
        }
    });
}

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();

    info!("Setting up peripherals");
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // D0/D1 on the XIAO ESP32-S3 are GPIO1/GPIO2; high switches the COB board's MOSFET on.
    let mut strips = [
        Output::new(peripherals.GPIO1, Level::Low, OutputConfig::default()),
        Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default()),
    ];

    let mut io = Io::new(peripherals.IO_MUX);
    io.set_interrupt_handler(on_touch);

    // The TTP223-B outputs high while touched. On the Grove I2C port its signal
    // wire lands on SCL: D5, GPIO6.
    let mut touch = Input::new(peripherals.GPIO6, InputConfig::default().with_pull(Pull::Down));
    critical_section::with(|cs| {
        // Rising edge only, so one tap = one switch, however long the finger stays.
        touch.listen(Event::RisingEdge);
        TOUCH.borrow_ref_mut(cs).replace(touch);
    });

    loop {
        // Mask off GPIO interrupts while we're checking
        let prev = unsafe { RunLevel::change(RunLevel::Interrupt(ElevatedRunLevel::Level3)) };

        if !TAPPED.load(Ordering::Acquire) {
            wait_for_interrupt();
        }

        // return GPIO interrupts to where we started
        unsafe { RunLevel::change(prev) };

        if TAPPED.swap(false, Ordering::Acquire) {
            for strip in &mut strips {
                strip.toggle();
            }
            info!("lamp {}", if strips[0].is_set_high() { "on" } else { "off" });
        }
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.3.0/examples
}
