# Day 8 — Threads and Synchronization

Two threads communicate via a message queue. A producer thread enqueues an
incrementing counter every second; a consumer thread dequeues and logs each value.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust thread entry points (`rust_producer`, `rust_consumer`, `main`) |
| `src/board_glue.c` | C shim: `K_MSGQ_DEFINE`, `K_THREAD_DEFINE` (compile-time macros, cannot be used from Rust directly) |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_LOG=y` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```
