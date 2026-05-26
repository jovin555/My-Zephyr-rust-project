# Day 16 — KXTJ3-1057 Accelerometer — CBOR Encoding over USB

Combines the KXTJ3-1057 custom I2C driver, zcbor encoding, USB CDC-ACM, and Zephyr
Shell — all logic in Rust, with C shims for compile-time macros.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust: CBOR encoding logic, shell handlers, `main` |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET`, `SHELL_CMD_REGISTER`, shell tree |
| `drivers/kxtj3/kxtj3.c` | KXTJ3-1057 I2C driver (C, unchanged) |
| `drivers/kxtj3/kxtj3.h` | KXTJ3 driver header |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_I2C=y`, `CONFIG_ZCBOR=y`, USB + shell settings |

## Wiring (nRF52840 DK)

| KXTJ3-1057 | nRF52840 DK |
|------------|-------------|
| VDD        | 3.3V        |
| GND        | GND         |
| SDA        | P0.26       |
| SCL        | P0.27       |
| ADDR       | GND (→ 0x0E)|

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Shell commands (over USB serial)

```
accel whoami          → verify WHO_AM_I = 0x35
accel read            → single reading as plain text
accel cbor            → send one CBOR-encoded frame
accel stream 50       → stream 50 CBOR frames at 200 ms intervals
accel range 4         → switch to ±4g range
```

## Python decoder

```bash
pip install pyserial cbor2 matplotlib
python3 tools/decode_accel.py --port /dev/ttyACM0 --plot
```

## CBOR frame structure

```
{ "seq": <uint32>, "x": <int32>, "y": <int32>, "z": <int32>, "rng": <uint8> }
```
