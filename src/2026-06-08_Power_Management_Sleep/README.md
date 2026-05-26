# Day 24 — Power Management and Sleep

Demonstrates Zephyr power management: puts the device into a low-power sleep state between events, waking on a button press or timer expiry.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `GPIO_DT_SPEC_GET` for LED and button |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + PM + GPIO configs |

> **Why `board_glue.c`?** `GPIO_DT_SPEC_GET` is a compile-time macro. The C shim exposes the LED and button `gpio_dt_spec` pointers to Rust via accessor functions.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Expected behaviour

The device enters sleep between events. Pressing Button 1 (SW0) wakes the device, toggles the LED, and logs the wake reason. A watchdog timer also triggers a periodic wake.
