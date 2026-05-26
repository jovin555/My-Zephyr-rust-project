# Day 11 — USB CDC-ACM Communication

The nRF52840 enumerates as a USB virtual serial port. After connecting, open a terminal
to observe the counter output. Any byte you send back is echoed with a prefix.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application: USB init, counter loop, echo |
| `src/board_glue.c` | C shim: `DEVICE_DT_GET(DT_NODELABEL(cdc_acm_uart0))` |
| `src/main.c` | Original C version (kept for reference) |
| `app.overlay` | CDC-ACM device tree overlay |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_USB_DEVICE_STACK=y`, `CONFIG_USB_CDC_ACM=y` |

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Connect

- Linux:   `minicom -D /dev/ttyACM0`
- macOS:   `screen /dev/tty.usbmodem* 115200`
- Windows: open the COMx port in PuTTY
