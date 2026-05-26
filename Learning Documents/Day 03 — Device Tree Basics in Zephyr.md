# Day 3 — Device Tree Basics in Zephyr

## Goal
Learn the fundamentals of Zephyr Device Tree and how hardware is described for your board.

## What you will learn
- What a Device Tree is and why Zephyr uses it
- The structure of `.dts` and overlay files
- How Zephyr uses `devicetree.h` macros to access hardware
- Common node properties and bindings

## Overview
Device Tree is a declarative hardware description language. In Zephyr, it describes peripherals, pin assignments, and board-specific configuration without hard-coding them in C.

### Key concepts
- **Node**: a hardware block such as `i2c0`, `gpio0`, or `uart1`
- **Property**: settings like `reg`, `status`, `label`, `pinctrl-0`
- **Overlay**: custom modifications on top of the base board tree
- **Bindings**: JSON files that define allowed properties for a node type

### Common macros
- `DT_NODELABEL(...)`
- `DT_ANY_INST_ON_BUS(...)`
- `DEVICE_DT_GET(...)`
- `DT_PROP(...)`

## Why this matters
Device Tree allows portable hardware code, so the same application can run on different boards with only config changes.

## Practice tasks
1. Open a board’s `.dts` file and locate an I2C or GPIO node.
2. Create an `app.overlay` that enables a peripheral and changes its `status` to `okay`.
3. Write a tiny `main.c` that fetches the device with `DEVICE_DT_GET`.

## Example folder
View the complete source code on GitHub: [src/2026-05-18_Device_Tree_Basics](https://github.com/jovin555/My-Zephyr-rust-project/tree/master/src/2026-05-18_Device_Tree_Basics)

## Next topic
Tomorrow, we will study Kconfig and `prj.conf` configuration in Zephyr.
---

## Rust note

Device Tree macros like `DEVICE_DT_GET` and `GPIO_DT_SPEC_GET` are C preprocessor macros that cannot be called directly from Rust. The solution is a thin C shim file (`src/board_glue.c`) that wraps the DT access and exposes it via a regular C function callable over FFI:

**`src/board_glue.c`:**
```c
#include <zephyr/device.h>
#include <zephyr/devicetree.h>

const struct device *board_get_uart0(void) {
    return DEVICE_DT_GET(DT_NODELABEL(uart0));
}
```

**`src/lib.rs`:**
```rust
#![no_std]
use core::ffi::c_void;

extern "C" {
    fn board_get_uart0() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let uart = board_get_uart0();
        if device_is_ready(uart) {
            zephyr::printk!("uart0 device is ready\n");
        }
        loop { zephyr::raw::k_msleep(1000); }
    }
}
```
