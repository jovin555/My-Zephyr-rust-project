#![no_std]

use core::ffi::{c_char, c_void};

extern "C" {
    fn board_led_init() -> i32;
    fn board_led_set(on: i32) -> i32;
    fn shell_print(sh: *const c_void, fmt: *const c_char, ...);
}

#[no_mangle]
pub extern "C" fn rust_cmd_ping(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    unsafe { shell_print(sh, b"pong\0".as_ptr() as *const c_char); }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_led_on(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    unsafe {
        board_led_set(1);
        shell_print(sh, b"LED on\0".as_ptr() as *const c_char);
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_led_off(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    unsafe {
        board_led_set(0);
        shell_print(sh, b"LED off\0".as_ptr() as *const c_char);
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_read_temp(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    unsafe { shell_print(sh, b"temperature: 23.50 C\0".as_ptr() as *const c_char); }
    0
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe { board_led_init(); }
    log::info!("Day 13: shell ready — type 'help'");
    0
}
