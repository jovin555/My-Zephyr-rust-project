# Capstone — Wireless Sensor Node

Combines accelerometer data (KXTJ3-1057 via SPI), CBOR encoding, and BLE notifications into a complete wireless sensor node. Shell commands control sampling rate and broadcast interval.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application (active build target) |
| `src/board_glue.c` | C shim: `BT_CONN_CB_DEFINE`, `SHELL_CMD_REGISTER`, `DEVICE_DT_GET`, `K_TIMER_DEFINE` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `drivers/kxtj3/kxtj3.c` | KXTJ3 accelerometer driver (kept as C, called via FFI) |
| `prj.conf` | `CONFIG_RUST=y` + BT + SPI + SHELL + LOG configs |

> **Why `board_glue.c`?** Multiple compile-time macros are required: BLE callbacks, shell registration, timer, and device-tree access. The C shim coordinates all of them and calls into `#[no_mangle]` Rust functions for application logic.

## Build and flash

```bash
cd src/capstone_wireless_sensor_node
west build -b nrf52840dk/nrf52840
west flash
```

## Shell commands

```
uart:~$ sensor start     # begin sampling and BLE advertising
uart:~$ sensor stop      # halt sampling
uart:~$ sensor rate 100  # set sampling interval in ms
uart:~$ sensor status    # print current state
```

## BLE output

Connect with nRF Connect. The custom GATT characteristic delivers CBOR-encoded `{x, y, z}` accelerometer frames as notifications.

## Wiring

| Signal | nRF52840 DK pin |
|--------|----------------|
| KXTJ3 SDA | P0.26 |
| KXTJ3 SCL | P0.27 |
| KXTJ3 INT | P0.11 |
| KXTJ3 VDD | 3.3 V |
| KXTJ3 GND | GND |
