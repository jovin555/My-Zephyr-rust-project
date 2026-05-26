#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Day 4: Kconfig and prj.conf example running.");
    loop {
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
