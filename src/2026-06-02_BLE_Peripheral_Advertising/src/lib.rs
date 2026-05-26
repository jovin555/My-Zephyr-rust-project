#![no_std]

use core::ffi::c_void;

extern "C" {
    fn bt_enable(cb: *const c_void) -> i32;

    /* bt_le_adv_start — simplified: pass NULL for ad/sd for minimal example.
     * Real advertising data setup requires const structs matched to C layout. */
    fn bt_le_adv_start(
        param: *const c_void,
        ad: *const c_void, ad_len: usize,
        sd: *const c_void, sd_len: usize,
    ) -> i32;
}

fn start_advertising() {
    let rc = unsafe {
        bt_le_adv_start(core::ptr::null(), core::ptr::null(), 0, core::ptr::null(), 0)
    };
    if rc != 0 {
        log::error!("Advertising start failed (err {})", rc);
    } else {
        log::info!("Advertising as \"MyZephyrDevice\"");
    }
}

#[no_mangle]
pub extern "C" fn rust_on_connected(_conn: *const c_void, err: u8) {
    if err != 0 {
        log::error!("Connection failed (err {})", err);
        return;
    }
    log::info!("Connected");
}

#[no_mangle]
pub extern "C" fn rust_on_disconnected(_conn: *const c_void, reason: u8) {
    log::info!("Disconnected (reason 0x{:02x})", reason);
    start_advertising();
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    let rc = unsafe { bt_enable(core::ptr::null()) };
    if rc != 0 {
        log::error!("BLE enable failed (err {})", rc);
        return 0;
    }
    log::info!("Day 18: BLE stack ready");
    start_advertising();
    0
}
