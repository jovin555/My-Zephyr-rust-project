#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_usb_uart() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn usb_enable(status_cb: *const c_void) -> i32;
    fn uart_line_ctrl_get(dev: *const c_void, ctrl: u32, val: *mut u32) -> i32;
    fn uart_fifo_read(dev: *const c_void, rx_data: *mut u8, size: i32) -> i32;
}

const UART_LINE_CTRL_DTR: u32 = 0x04;

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let usb_uart = board_get_usb_uart();
        if !device_is_ready(usb_uart) {
            return 0;
        }
        if usb_enable(core::ptr::null()) != 0 {
            return 0;
        }

        let mut dtr: u32 = 0;
        while dtr == 0 {
            uart_line_ctrl_get(usb_uart, UART_LINE_CTRL_DTR, &mut dtr);
            zephyr::raw::k_msleep(100);
        }

        log::info!("Day 11: USB CDC-ACM ready");

        let mut count: i32 = 0;
        let mut rx_buf = [0u8; 64];

        loop {
            zephyr::printk!("count: {}\n", count);
            count += 1;

            let len = uart_fifo_read(usb_uart, rx_buf.as_mut_ptr(), rx_buf.len() as i32 - 1);
            if len > 0 {
                rx_buf[len as usize] = 0;
                zephyr::printk!("echo: {}\n",
                    core::str::from_utf8(&rx_buf[..len as usize]).unwrap_or("?"));
            }
            zephyr::raw::k_msleep(1000);
        }
    }
}
