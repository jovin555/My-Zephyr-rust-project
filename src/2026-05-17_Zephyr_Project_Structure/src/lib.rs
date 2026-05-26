#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    zephyr::printk!("Day 2: Zephyr project structure example is running.\n");
    loop {
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
