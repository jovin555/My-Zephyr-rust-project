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
            zephyr::printk!("Day 3: uart0 device is ready via Device Tree.\n");
        } else {
            zephyr::printk!("Day 3: uart0 device is not ready.\n");
        }
        loop {
            zephyr::raw::k_msleep(1000);
        }
    }
}
