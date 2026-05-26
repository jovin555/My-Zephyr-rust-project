#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    zephyr::printk!("Hello Zephyr! This is Day 1 of learning Zephyr.\n");
    loop {
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
