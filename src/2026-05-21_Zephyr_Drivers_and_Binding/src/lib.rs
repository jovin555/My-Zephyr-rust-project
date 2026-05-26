#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_uart0() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn uart_poll_out(dev: *const c_void, out_char: u8);
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let uart = board_get_uart0();
        if !device_is_ready(uart) {
            zephyr::printk!("Day 6: uart0 is not ready.\n");
            return 0;
        }
        zephyr::printk!("Day 6: uart0 is ready. Sending test output...\n");
        uart_poll_out(uart, b'Z');
        uart_poll_out(uart, b'\n');
        loop {
            zephyr::raw::k_msleep(2000);
        }
    }
}
