#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    let mut count: i32 = 0;
    loop {
        zephyr::printk!("Day 5: Hello from Zephyr app loop ({})!\n", count);
        count += 1;
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
