#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_bme280() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn sensor_sample_fetch(dev: *const c_void) -> i32;
    fn sensor_channel_get(dev: *const c_void, chan: i32, val: *mut SensorValue) -> i32;
}

#[repr(C)]
struct SensorValue {
    val1: i32,
    val2: i32,
}

const SENSOR_CHAN_AMBIENT_TEMP: i32 = 13;
const SENSOR_CHAN_PRESS: i32 = 14;
const SENSOR_CHAN_HUMIDITY: i32 = 16;

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let bme280 = board_get_bme280();
        if !device_is_ready(bme280) {
            log::error!("Day 14: BME280 not ready — check wiring and I2C address in app.overlay");
            return 0;
        }
        log::info!("Day 14: BME280 ready, reading every 2 s");

        let mut temp  = SensorValue { val1: 0, val2: 0 };
        let mut press = SensorValue { val1: 0, val2: 0 };
        let mut hum   = SensorValue { val1: 0, val2: 0 };

        loop {
            if sensor_sample_fetch(bme280) < 0 {
                log::error!("Failed to fetch sample");
                zephyr::raw::k_msleep(2000);
                continue;
            }
            sensor_channel_get(bme280, SENSOR_CHAN_AMBIENT_TEMP, &mut temp);
            sensor_channel_get(bme280, SENSOR_CHAN_PRESS,        &mut press);
            sensor_channel_get(bme280, SENSOR_CHAN_HUMIDITY,     &mut hum);

            log::info!("Temp:  {}.{:02} C",
                temp.val1,  temp.val2.unsigned_abs()  / 10000);
            log::info!("Press: {}.{:02} kPa",
                press.val1, press.val2.unsigned_abs() / 10000);
            log::info!("Hum:   {}.{:02} %",
                hum.val1,   hum.val2.unsigned_abs()   / 10000);

            zephyr::raw::k_msleep(2000);
        }
    }
}
