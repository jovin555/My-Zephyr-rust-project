# Day 14 — I2C Sensor Integration

Reads temperature, pressure, and humidity from a BME280 over I2C using Zephyr's
sensor subsystem and logs the values every 2 seconds.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application: sensor fetch/get loop via `extern "C"` FFI |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET_ANY(bosch_bme280)` |
| `src/main.c` | Original C version (kept for reference) |
| `app.overlay` | BME280 I2C device tree overlay |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_I2C=y`, `CONFIG_SENSOR=y`, `CONFIG_BME280=y` |

## Wiring (nRF52840 DK)

| BME280 pin | nRF52840 DK pin |
|------------|-----------------|
| VCC        | 3.3V            |
| GND        | GND             |
| SDA        | P0.26           |
| SCL        | P0.27           |

If your BME280 module has SDO pulled high, change `reg = <0x76>` to `<0x77>` in `app.overlay`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
