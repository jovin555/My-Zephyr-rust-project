#![no_std]

use core::ffi::c_void;

/* ADC DT spec layout mirrors struct adc_dt_spec in Zephyr (opaque — accessed via C helpers). */
extern "C" {
    fn board_get_adc_ch() -> *const c_void;
    fn adc_is_ready_dt(spec: *const c_void) -> bool;
    fn adc_channel_setup_dt(spec: *const c_void) -> i32;
    fn adc_sequence_init_dt(spec: *const c_void, seq: *mut AdcSequence);
    fn adc_read(dev: *const c_void, seq: *const AdcSequence) -> i32;
    fn adc_raw_to_millivolts_dt(spec: *const c_void, mv: *mut i32) -> i32;

    /* The adc_dt_spec contains a device pointer at offset 0 */
    fn adc_dt_spec_dev(spec: *const c_void) -> *const c_void;
}

#[repr(C)]
struct AdcSequence {
    options:     *const c_void,
    channels:    u32,
    buffer:      *mut i16,
    buffer_size: usize,
    resolution:  u8,
    oversampling: u8,
    calibrate:   bool,
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let adc_ch = board_get_adc_ch();
        if !adc_is_ready_dt(adc_ch) {
            log::error!("Day 20: ADC not ready");
            return 0;
        }
        let rc = adc_channel_setup_dt(adc_ch);
        if rc != 0 {
            log::error!("ADC channel setup failed: {}", rc);
            return 0;
        }
        log::info!("Day 20: ADC ready on AIN2 (P0.04), reading every 1 s");

        let mut raw: i16 = 0;
        let mut seq = AdcSequence {
            options:     core::ptr::null(),
            channels:    0,
            buffer:      &mut raw,
            buffer_size: core::mem::size_of::<i16>(),
            resolution:  0,
            oversampling: 0,
            calibrate:   false,
        };
        adc_sequence_init_dt(adc_ch, &mut seq);

        let dev = adc_dt_spec_dev(adc_ch);
        loop {
            let rc = adc_read(dev, &seq);
            if rc != 0 {
                log::error!("ADC read failed: {}", rc);
            } else {
                let mut mv = raw as i32;
                adc_raw_to_millivolts_dt(adc_ch, &mut mv);
                log::info!("raw={:5}   voltage={:4} mV", raw, mv);
            }
            zephyr::raw::k_msleep(1000);
        }
    }
}
