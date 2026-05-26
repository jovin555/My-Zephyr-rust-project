# Release Notes — Embedded Firmware with Zephyr RTOS

## Version 2.0 — May 2026

**Rust edition.**

All 24 example projects have been converted from C to Rust using Zephyr 4.4's native `CONFIG_RUST=y` support. The original C sources (`src/main.c`) are retained in each project for reference.

### What changed

- Every project now builds from `src/lib.rs` instead of `src/main.c`
- Projects requiring compile-time Device Tree macros include a `src/board_glue.c` shim (18 of 24 projects)
- All `prj.conf` files include `CONFIG_RUST=y`
- All documentation updated: per-project READMEs, root README, Learning Documents, workspace setup guide
- Rust toolchain setup section added to `Docs/Zephyr_Workspace_Setup.md`

### Rust patterns used

- `#![no_std]` — no standard library (embedded target)
- `#[no_mangle] pub extern "C" fn main() -> i32` — entry point called by Zephyr kernel
- `extern "C" { ... }` FFI blocks for all Zephyr C API calls
- `#[repr(C)]` structs for data shared across the FFI boundary
- `core::sync::atomic` for shared mutable state between threads/ISRs
- `log` crate (`log::info!`, `log::error!`) backed by `CONFIG_LOG`

### Known limitations

- Examples target Linux (Ubuntu 22.04). Windows/macOS setup not covered.
- No MCUboot OTA update example in this edition.
- Rust async/await and Embassy RTOS integration are not covered.

---

## Version 1.0 — May 2026

**Initial release.**

This is the first edition of *Embedded Firmware with Zephyr RTOS: A Practical Guide from LED to Custom PCB*.

### What's included

- 24 structured lessons covering Zephyr RTOS on the nRF52840
- Complete, buildable source code for every day
- Custom I2C driver for the KXTJ3-1057 accelerometer
- USB CDC-ACM communication with CBOR encoding and Python decoder
- BLE peripheral advertising, SPI flash, ADC, PWM, and NVS storage
- Work queues, kernel timers, and power management (sub-µA System OFF)
- Full custom PCB board definition skeleton
- Zephyr 4.x workspace setup guide (SDK 1.0.1, Python 3.12)

### Hardware covered

- Nordic nRF52840 DK
- KXTJ3-1057 3-axis accelerometer
- W25Q SPI flash
- Custom nRF52840-based PCB (board definition template)

### Known limitations

- Examples target Linux (Ubuntu 22.04). Windows/macOS setup not covered.
- No MCUboot OTA update example in this edition.
- BLE GATT services and LwM2M are planned for a future edition.

---

## Planned for Version 1.1

- MCUboot OTA firmware update
- BLE GATT service with sensor data notifications
- LwM2M cloud integration example
