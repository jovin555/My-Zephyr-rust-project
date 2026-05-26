# Day 6 — Zephyr Drivers and Device Binding

Gets the `uart0` device handle via Device Tree, checks readiness, and sends a character
using `uart_poll_out`.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim wrapping `DEVICE_DT_GET(DT_NODELABEL(uart0))` for Rust FFI |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_SERIAL=y` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
