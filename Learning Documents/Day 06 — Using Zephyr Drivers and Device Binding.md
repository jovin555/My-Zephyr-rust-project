# Day 6 — Using Zephyr Drivers and Device Binding

## Goal
Learn how Zephyr drivers are accessed in code and how to bind to hardware devices.

## What you will learn
- The difference between `device_get_binding()` and `DEVICE_DT_GET()`
- How to use Zephyr device driver APIs
- How to check device readiness
- How to work with common peripherals like GPIO, I2C, and UART

## Overview
Zephyr provides a device model where peripherals are exposed as `struct device` objects. Your application can request these devices by name or via Device Tree macros.

### Driver access patterns
- `device_get_binding("UART_0")` for named devices
- `DEVICE_DT_GET(DT_NODELABEL(uart0))` for Device Tree-based access
- `device_is_ready(dev)` to verify the device

### Example workflow
1. Enable the peripheral in `prj.conf` and overlay
2. Get the device binding in `main()`
3. Use the driver API for operations like GPIO set/reset or I2C read/write

## Why this matters
Correct device binding ensures your code works with the actual hardware and is portable across boards.

## Practice tasks
1. Bind to a GPIO device and toggle an LED.
2. Bind to a UART device and send a test string.
3. Explore a sample driver API such as sensor, PWM, or I2C.

## Example folder
View the complete source code on GitHub: [src/2026-05-21_Zephyr_Drivers_and_Binding](https://github.com/jovin555/My-Zephyr-rust-project/tree/master/src/2026-05-21_Zephyr_Drivers_and_Binding)

## Next topic
Tomorrow, we will cover debugging and testing Zephyr applications.
---

## Rust note

Zephyr driver APIs are C functions and can be called from Rust via `extern "C"` FFI. Device pointers obtained from `board_glue.c` are passed as `*const c_void`:

```rust
#![no_std]
use core::ffi::c_void;

extern "C" {
    fn board_get_sensor_dev() -> *const c_void;
    fn sensor_sample_fetch(dev: *const c_void) -> i32;
    fn sensor_channel_get(dev: *const c_void, chan: i32, val: *mut SensorValue) -> i32;
}

#[repr(C)]
struct SensorValue { val1: i32, val2: i32 }

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let dev = board_get_sensor_dev();
        let mut val = SensorValue { val1: 0, val2: 0 };
        let ret = sensor_sample_fetch(dev);
        if ret < 0 { return ret; }
        sensor_channel_get(dev, 14, &mut val); // SENSOR_CHAN_AMBIENT_TEMP = 14
        zephyr::printk!("Temp: {}.{} C\n", val.val1, val.val2.abs() / 10000);
        loop { zephyr::raw::k_msleep(2000); }
    }
}
```

`#[repr(C)]` ensures the `SensorValue` struct has the same memory layout as Zephyr's `struct sensor_value`.
