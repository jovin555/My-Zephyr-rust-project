#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_led_init() -> i32;
    fn board_get_led() -> *const c_void;
    fn gpio_pin_toggle_dt(spec: *const c_void) -> i32;
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        if board_led_init() != 0 {
            log::error!("Day 10: LED GPIO not ready");
            return 0;
        }
        log::info!("Day 10: custom board running, blinking LED");
        loop {
            gpio_pin_toggle_dt(board_get_led());
            zephyr::raw::k_msleep(500);
        }
    }
}
