#![no_std]

use core::ffi::c_void;

extern "C" {
    static counter_queue: c_void;
    fn k_msgq_put(msgq: *const c_void, data: *const c_void, timeout: u64) -> i32;
    fn k_msgq_get(msgq: *const c_void, data: *mut c_void, timeout: u64) -> i32;
}

const K_NO_WAIT: u64 = 0;
const K_FOREVER: u64 = u64::MAX;

#[no_mangle]
pub extern "C" fn rust_producer(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void) {
    let mut count: i32 = 0;
    loop {
        unsafe {
            k_msgq_put(
                &counter_queue as *const c_void,
                &count as *const i32 as *const c_void,
                K_NO_WAIT,
            );
            count += 1;
            zephyr::raw::k_msleep(1000);
        }
    }
}

#[no_mangle]
pub extern "C" fn rust_consumer(_a: *mut c_void, _b: *mut c_void, _c: *mut c_void) {
    let mut value: i32 = 0;
    loop {
        unsafe {
            k_msgq_get(
                &counter_queue as *const c_void,
                &mut value as *mut i32 as *mut c_void,
                K_FOREVER,
            );
        }
        log::info!("Day 8: received {}", value);
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Day 8: threads and synchronization started");
    0
}
