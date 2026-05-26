# Day 18 — BLE Peripheral Advertising

Advertises as a BLE peripheral with a custom device name. Logs connection and disconnection events.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `BT_CONN_CB_DEFINE` callback registration |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + BT + peripheral configs |

> **Why `board_glue.c`?** `BT_CONN_CB_DEFINE` is a C macro that populates a linker section with callback pointers. The C glue registers static wrappers that call Rust functions `rust_on_connected` and `rust_on_disconnected`.

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Usage

After flashing, the device will begin advertising as `MyZephyrDevice`. Scan and connect with nRF Connect or any BLE central. Connection events appear on the RTT/UART log.
