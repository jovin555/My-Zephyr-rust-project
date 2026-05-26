# Day 2 — Zephyr Project Structure

Demonstrates the minimal required project layout: `CMakeLists.txt`, `prj.conf`, and a single Rust source file.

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
