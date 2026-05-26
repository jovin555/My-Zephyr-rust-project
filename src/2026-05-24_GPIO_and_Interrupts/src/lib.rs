#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_gpio_init() -> i32;
    fn board_get_led() -> *const c_void;
    fn gpio_pin_toggle_dt(spec: *const c_void) -> i32;
}

#[no_mangle]
pub extern "C" fn rust_btn_handler(
    _dev: *const c_void,
    _cb: *const c_void,
    _pins: u32,
) {
    unsafe { gpio_pin_toggle_dt(board_get_led()); }
    log::info!("Day 9: button pressed, LED toggled");
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        if board_gpio_init() != 0 {
            log::error!("Day 9: GPIO device not ready");
            return 0;
        }
    }
    log::info!("Day 9: GPIO interrupt ready, press sw0");
    0
}
