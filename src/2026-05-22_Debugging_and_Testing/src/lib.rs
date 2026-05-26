#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    let mut step: i32 = 0;
    loop {
        log::info!("Day 7: debug step {}", step);
        step += 1;
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
