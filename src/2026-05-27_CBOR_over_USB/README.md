# Day 12 — CBOR Encoding over USB

Encodes a sensor data map `{"temp": <val>, "hum": <val>, "seq": <n>}` using zcbor
and sends the binary frame over USB CDC-ACM every second.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application: CBOR encoding via `extern "C"` zcbor FFI calls |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET(DT_NODELABEL(cdc_acm_uart0))` |
| `src/main.c` | Original C version (kept for reference) |
| `app.overlay` | CDC-ACM device tree overlay |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_USB_CDC_ACM=y`, `CONFIG_ZCBOR=y` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Decode on PC (Python)

```bash
pip install pyserial cbor2
python3 -c "
import serial, cbor2, time
s = serial.Serial('/dev/ttyACM0', timeout=2)
while True:
    ln = s.readline()
    if ln:
        print(cbor2.loads(ln.strip()))
"
```
