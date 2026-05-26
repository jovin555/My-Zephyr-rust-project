# Day 21 — PWM LED Dimming

Produces a breathing LED effect by smoothly ramping PWM duty cycle up and down using the `pwm_led0` alias from the device tree.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `PWM_DT_SPEC_GET(DT_ALIAS(pwm_led0))` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + PWM configs |

> **Why `board_glue.c`?** `PWM_DT_SPEC_GET` is a compile-time macro. The C shim exposes the resolved `pwm_dt_spec` via `board_get_pwm_led()`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Expected behaviour

LED1 on the nRF52840 DK slowly fades in and out in a continuous breathing pattern.
