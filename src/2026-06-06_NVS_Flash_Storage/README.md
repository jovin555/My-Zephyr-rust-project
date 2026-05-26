# Day 22 — NVS Flash Storage

Stores and retrieves a counter value in Non-Volatile Storage (NVS) so it persists across power cycles.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) — no board_glue needed |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + NVS + FLASH configs |

> **No `board_glue.c`** — NVS uses runtime API calls (`nvs_mount`, `nvs_read`, `nvs_write`) with addresses passed as values, so no compile-time DT macros are needed. All FFI is declared directly in `src/lib.rs`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Expected output

```
[00:00:00.050] NVS: boot count = 1
[00:00:00.050] NVS: boot count written
```

Each power cycle increments and persists the counter.
