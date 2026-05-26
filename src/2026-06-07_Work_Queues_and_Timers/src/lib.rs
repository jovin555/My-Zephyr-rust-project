#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_gpio_init() -> i32;
    fn board_work_init();
    fn board_reschedule_status();
    fn board_get_led() -> *const c_void;
    fn gpio_pin_toggle_dt(spec: *const c_void) -> i32;
    fn k_uptime_get() -> i64;
}

#[no_mangle]
pub extern "C" fn rust_toggle_handler(_work: *mut c_void) {
    unsafe {
        gpio_pin_toggle_dt(board_get_led());
        log::info!("LED toggled at {} ms", k_uptime_get());
    }
}

#[no_mangle]
pub extern "C" fn rust_status_handler(_work: *mut c_void) {
    unsafe {
        log::info!("Status: uptime={} s", k_uptime_get() / 1000);
        board_reschedule_status();
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        if board_gpio_init() != 0 {
            log::error!("LED GPIO not ready");
            return 0;
        }
        board_work_init();
        log::info!("Day 23: timers and work queues running");
    }
    0
}
