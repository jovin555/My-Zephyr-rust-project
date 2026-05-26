# Day 19 — SPI Communication

Demonstrates SPI NOR flash access: erases a sector, writes data, reads it back, and verifies the round-trip.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET` for the flash node |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + SPI + FLASH configs |

> **Why `board_glue.c`?** `DEVICE_DT_GET` is a compile-time macro that resolves a device-tree node to a `struct device *`. The C shim exposes this as `board_get_flash_dev()` callable from Rust via `extern "C"`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Expected output

```
[00:00:00.123] SPI flash erase OK
[00:00:00.145] SPI flash write OK
[00:00:00.167] SPI flash read OK — data verified
```
