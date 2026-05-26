# Day 4 — Kconfig and prj.conf

Demonstrates how `CONFIG_LOG=y` enables the Zephyr logging subsystem, and how to
call `log::info!()` from Rust.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_LOG=y`, `CONFIG_LOG_DEFAULT_LEVEL=3` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
