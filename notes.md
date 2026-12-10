# Notes

## 2026-12-10: Firmware hung before `main`

**Symptom:** After flashing, the board printed nothing. `espflash monitor` kept warning that the
serial port had disconnected and was reconnecting.

**Cause:** A bug in the startup code from the `xtensa-lx-rt` crate (version 0.23), which esp-hal 1.2
depends on. The esp toolchain (rustc 1.100 nightly) laid that code out in the wrong order in memory.
So the chip never reached `main`: it ran into an exception handler with a bad stack pointer and hung
until the watchdog reset it, about every 8.5 seconds. Those resets were the disconnects.
This was found by halting the CPU with `probe-rs` and reading the disassembly.
The `xtensa-lx-rt` 0.24.0 changelog lists the fix: "`Reset` now reaches `main` when built with the
rustc 1.99 Xtensa toolchain."

**Changes:**
- `Cargo.toml`: `rust-version` 1.95 → 1.100; esp-hal 1.2 → 1.3; esp-bootloader-esp-idf 0.6 → 0.7;
  esp-backtrace 0.20 → 0.21; esp-println 0.18 → 0.19. Together these bring in `xtensa-lx-rt` 0.24.
- `src/bin/main.rs`: in esp-hal 1.3, `esp_hal::delay::Delay` is only available with the `unstable`
  feature. It was replaced with a short `delay_millis` closure that busy-waits on the stable
  `esp_hal::time::Instant`. The examples link now points at v1.3.0.

**Result:** The board boots, prints `hello?`, then logs `Hello, now I sleep` and `Blinking LED`
every 500 ms. Over a 12-second check the USB port stayed connected the whole time.

**Good to know:**
- The release build gives a harmless linker warning: "LOAD segment with RWX permissions".
- Flash and watch the output with `cargo run --release` in a terminal. Its runner adds `--monitor`,
  which waits for keyboard input, so it only works in an interactive terminal.
- esp-println 0.19 is deprecated in favour of `esp-log`. It still works; switching is optional.
