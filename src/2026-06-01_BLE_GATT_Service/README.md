# Day 17 — BLE GATT Service

Implements a custom BLE GATT service with a characteristic that clients can read and write. Shell commands allow triggering notifications from the device side.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `BT_CONN_CB_DEFINE`, `SHELL_CMD_REGISTER`, `DEVICE_DT_GET` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y` + BT + SHELL configs |

> **Why `board_glue.c`?** `BT_CONN_CB_DEFINE` and `SHELL_CMD_REGISTER` are C linker-section macros that cannot be expressed in Rust. The C shim registers static wrappers pointing to `#[no_mangle]` Rust functions (`rust_on_connected`, `rust_on_disconnected`, `rust_cmd_notify`).

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Shell commands (via USB CDC ACM)

```
uart:~$ gatt notify   # send a notification to connected BLE client
uart:~$ gatt status   # print connection status
```

## BLE connection

Connect with a phone app (e.g., nRF Connect) and discover the custom service UUID. Write to the characteristic or subscribe for notifications.
