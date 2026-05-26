# Day 1 — Introduction to Zephyr RTOS

Minimal Zephyr example: prints a greeting then sleeps in a 1-second loop.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | Feature configuration (`CONFIG_RUST=y`, `CONFIG_PRINTK=y`) |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
