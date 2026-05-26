# Day 20 — ADC Reading

Reads an analog voltage from an ADC channel defined in the device tree and prints the millivolt value every second.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `ADC_DT_SPEC_GET(DT_PATH(zephyr_user))` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + ADC configs |

> **Why `board_glue.c`?** `ADC_DT_SPEC_GET` is a compile-time macro that builds an `adc_dt_spec` struct from the device tree. The C shim exposes it via `board_get_adc_ch()` returning a `const struct adc_dt_spec *`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Wiring

Connect a voltage source (0–3.3 V) to the AIN0 pin (P0.02 on nRF52840 DK).

## Expected output

```
[00:00:01.000] ADC raw: 1024  mV: 825
[00:00:02.000] ADC raw: 1100  mV: 887
```
