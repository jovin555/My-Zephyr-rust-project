#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_gpio_init() -> i32;
    fn board_get_led() -> *const c_void;
    fn board_get_btn() -> *const c_void;
    fn gpio_pin_toggle_dt(spec: *const c_void) -> i32;
    fn gpio_pin_get_dt(spec: *const c_void) -> i32;
    fn gpio_pin_configure_dt(spec: *const c_void, flags: u32) -> i32;
    fn gpio_pin_interrupt_configure_dt(spec: *const c_void, flags: u32) -> i32;
    fn pm_state_force(cpu: u32, info: *const PmStateInfo) -> i32;
}

/* Must match Zephyr's enum pm_state + struct pm_state_info */
const PM_STATE_SOFT_OFF: u32 = 5;
const GPIO_INPUT: u32 = 1 << 8;
const GPIO_INT_LEVEL_ACTIVE: u32 = 0x31;

#[repr(C)]
struct PmStateInfo {
    state:        u32,
    substate_id:  u16,
    exit_latency: u32,
}

fn enter_system_off() {
    log::info!("Entering System OFF — press RESET to wake");
    unsafe {
        zephyr::raw::k_msleep(100);
        gpio_pin_configure_dt(board_get_btn(), GPIO_INPUT);
        gpio_pin_interrupt_configure_dt(board_get_btn(), GPIO_INT_LEVEL_ACTIVE);
        pm_state_force(0, &PmStateInfo { state: PM_STATE_SOFT_OFF, substate_id: 0, exit_latency: 0 });
        zephyr::raw::k_msleep(i32::MAX);
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        if board_gpio_init() != 0 {
            log::error!("GPIO not ready");
            return 0;
        }
        log::info!("Day 24: PM enabled — hold sw0 >2 s for System OFF");

        let mut cycle: i32 = 0;
        loop {
            gpio_pin_toggle_dt(board_get_led());
            log::info!("Cycle {} — sleeping 5 s (PM will reduce current)", cycle);
            cycle += 1;

            let mut held_ms: i32 = 0;
            while gpio_pin_get_dt(board_get_btn()) != 0 && held_ms < 2000 {
                zephyr::raw::k_msleep(50);
                held_ms += 50;
            }
            if held_ms >= 2000 {
                enter_system_off();
            }
            zephyr::raw::k_msleep(5000);
        }
    }
}
