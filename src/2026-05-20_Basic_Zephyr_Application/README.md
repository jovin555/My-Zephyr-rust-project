# Day 5 — Basic Zephyr Application

Classic counter loop: prints an incrementing value every second using `zephyr::printk!`.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | Feature configuration (`CONFIG_RUST=y`) |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
