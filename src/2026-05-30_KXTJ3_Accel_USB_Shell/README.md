# Day 15 — KXTJ3-1057 Accelerometer with USB Shell

Custom I2C driver for the KXTJ3-1057 3-axis accelerometer, exposed through a Zephyr
Shell over USB CDC-ACM. All shell handlers are written in Rust; the KXTJ3 driver
and shell registrations remain in C and are called via FFI.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust shell handlers + `main` (calls kxtj3 C driver via FFI) |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET`, `SHELL_CMD_REGISTER`, `SHELL_STATIC_SUBCMD_SET_CREATE` |
| `drivers/kxtj3/kxtj3.c` | KXTJ3-1057 I2C driver (C, unchanged) |
| `drivers/kxtj3/kxtj3.h` | KXTJ3 driver header |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_I2C=y`, `CONFIG_SHELL=y`, USB settings |

## Wiring (nRF52840 DK)

| KXTJ3-1057 | nRF52840 DK |
|------------|-------------|
| VDD        | 3.3V        |
| GND        | GND         |
| SDA        | P0.26       |
| SCL        | P0.27       |
| ADDR       | GND (→ 0x0E)|

If ADDR is tied to 3.3V, change `KXTJ3_ADDR` in `src/lib.rs` to `0x0F`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Shell commands

```
accel whoami          → Read WHO_AM_I (expect 0x35)
accel read            → Single X Y Z reading in mg
accel stream 20       → Stream 20 readings at 200 ms intervals
accel range 4         → Switch to ±4g measurement range
help                  → List all available commands
```
