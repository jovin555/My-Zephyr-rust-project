# Day 10 — Custom PCB Board Definition

Demonstrates registering a custom board target in Zephyr and blinking an LED
defined in that board's Device Tree.

The `boards/arm/my_custom_board/` directory contains a skeleton board definition
based on the nRF52840. Update pin numbers to match your actual PCB schematic.

## Source files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Rust application: LED blink loop |
| `src/board_glue.c` | C shim: `GPIO_DT_SPEC_GET(DT_ALIAS(led0), gpios)` |
| `src/main.c` | Original C version (kept for reference) |
| `CMakeLists.txt` | Zephyr build definition |
| `prj.conf` | `CONFIG_RUST=y`, `CONFIG_GPIO=y`, `CONFIG_LOG=y` |

## Build against the custom board

```bash
west build -b my_custom_board
```

## Build against nRF52840 DK (for testing without custom PCB)

```bash
west build -b nrf52840dk/nrf52840
```
