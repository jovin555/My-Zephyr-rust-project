#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_flash() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn flash_erase(dev: *const c_void, offset: usize, size: usize) -> i32;
    fn flash_write(dev: *const c_void, offset: usize, data: *const u8, len: usize) -> i32;
    fn flash_read(dev: *const c_void, offset: usize, data: *mut u8, len: usize) -> i32;
}

const TEST_ADDR:   usize = 0x000000;
const SECTOR_SIZE: usize = 4096;

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let flash_dev = board_get_flash();
        if !device_is_ready(flash_dev) {
            log::error!("Day 19: SPI flash not ready — check wiring");
            return 0;
        }
        log::info!("Day 19: SPI flash ready");

        log::info!("Erasing sector at 0x{:06X}...", TEST_ADDR);
        let rc = flash_erase(flash_dev, TEST_ADDR, SECTOR_SIZE);
        if rc != 0 { log::error!("Erase failed: {}", rc); return 0; }

        let msg = b"Hello from Zephyr SPI!";
        log::info!("Writing: \"Hello from Zephyr SPI!\"");
        let rc = flash_write(flash_dev, TEST_ADDR, msg.as_ptr(), msg.len());
        if rc != 0 { log::error!("Write failed: {}", rc); return 0; }

        let mut read_buf = [0u8; 64];
        let rc = flash_read(flash_dev, TEST_ADDR, read_buf.as_mut_ptr(), msg.len());
        if rc != 0 { log::error!("Read failed: {}", rc); return 0; }

        let read_str = core::str::from_utf8(&read_buf[..msg.len()]).unwrap_or("?");
        log::info!("Read back: \"{}\"", read_str);

        if &read_buf[..msg.len()] == msg.as_slice() {
            log::info!("Verification PASSED");
        } else {
            log::error!("Verification FAILED");
        }
    }
    0
}
