#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_pwm_led() -> *const c_void;
    fn pwm_is_ready_dt(spec: *const c_void) -> bool;
    fn pwm_set_dt(spec: *const c_void, period: u32, pulse: u32) -> i32;
    fn pwm_dt_spec_period(spec: *const c_void) -> u32;
}

const STEPS:   u32 = 50;
const STEP_MS: i32 = 20;

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let pwm_led = board_get_pwm_led();
        if !pwm_is_ready_dt(pwm_led) {
            log::error!("Day 21: PWM device not ready");
            return 0;
        }

        let period = pwm_dt_spec_period(pwm_led);
        log::info!("Day 21: PWM breathing on LED1 (period={} ns)", period);
        let step = period / STEPS;

        loop {
            /* Fade in */
            let mut pulse = 0u32;
            while pulse <= period {
                pwm_set_dt(pwm_led, period, pulse);
                zephyr::raw::k_msleep(STEP_MS);
                pulse += step;
            }
            /* Fade out */
            let mut pulse = period;
            while pulse > 0 {
                pwm_set_dt(pwm_led, period, pulse);
                zephyr::raw::k_msleep(STEP_MS);
                pulse = pulse.saturating_sub(step);
            }
        }
    }
}
