# Day 23 — Work Queues and Timers

Uses a Zephyr timer to fire a work item on the system work queue. The work item toggles an LED and a second timer prints periodic status.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `K_TIMER_DEFINE`, `GPIO_DT_SPEC_GET`, `k_work_init` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + GPIO configs |

> **Why `board_glue.c`?** `K_TIMER_DEFINE` and `GPIO_DT_SPEC_GET` are compile-time macros. The C shim owns the timer and GPIO objects and calls Rust handlers `rust_toggle_handler` and `rust_status_handler` on expiry.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Expected behaviour

LED1 toggles every 500 ms. A status message prints every 5 s showing the toggle count.
