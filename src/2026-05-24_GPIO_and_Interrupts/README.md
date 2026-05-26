# Day 9 — GPIO and Interrupts

Press button `sw0` to toggle `led0` via a GPIO interrupt callback implemented in Rust.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust `rust_btn_handler` interrupt callback + `main` |
| `src/board_glue.c` | C shim: `GPIO_DT_SPEC_GET`, interrupt registration, `gpio_init_callback` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_GPIO=y`, `CONFIG_LOG=y` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
