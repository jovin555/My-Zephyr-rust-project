# Day 3 — Device Tree Basics

Retrieves the `uart0` device handle via a Device Tree macro and checks whether it is ready.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim wrapping `DEVICE_DT_GET(DT_NODELABEL(uart0))` for Rust FFI |
| `src/main.c` | Original C version (kept for reference) |
| `app.overlay` | Device Tree overlay |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | Feature configuration (`CONFIG_RUST=y`) |

> **Why `board_glue.c`?** `DEVICE_DT_GET` is a C compile-time macro. Rust calls a
> thin C wrapper function instead of using the macro directly.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
