# Day 13 — Zephyr Shell Subsystem

Interactive shell over UART with custom commands implemented in Rust.
Shell command registration (`SHELL_CMD_REGISTER`) stays in C; the handler
functions are `#[no_mangle] extern "C"` Rust functions.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust shell handlers (`rust_cmd_ping`, `rust_cmd_led_on`, etc.) + `main` |
| `src/board_glue.c` | C shim: `GPIO_DT_SPEC_GET`, `SHELL_CMD_REGISTER`, `SHELL_STATIC_SUBCMD_SET_CREATE` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_SHELL=y`, `CONFIG_GPIO=y` |

## Commands available

- `ping`       — replies with "pong"
- `led on`     — turns led0 on
- `led off`    — turns led0 off
- `read temp`  — prints a simulated temperature

## Build and flash

```bash
west build -b nrf52840dk/nrf52840
west flash
```

## Connect

Open a serial terminal on the UART (115200 baud). Type `help` to list all commands.
