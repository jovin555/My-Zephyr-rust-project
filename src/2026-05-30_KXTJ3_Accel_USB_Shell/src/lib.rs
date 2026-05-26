#![no_std]

use core::ffi::{c_char, c_void};

/* kxtj3 C driver FFI */
extern "C" {
    fn kxtj3_init(i2c: *const c_void, addr: u8) -> i32;
    fn kxtj3_who_am_i(i2c: *const c_void, addr: u8, id: *mut u8) -> i32;
    fn kxtj3_set_range(i2c: *const c_void, addr: u8, range_g: u8) -> i32;
    fn kxtj3_read(i2c: *const c_void, addr: u8, out: *mut Kxtj3Data) -> i32;
}

extern "C" {
    fn board_get_i2c() -> *const c_void;
    fn board_get_usb_uart() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn usb_enable(cb: *const c_void) -> i32;
    fn uart_line_ctrl_get(dev: *const c_void, ctrl: u32, val: *mut u32) -> i32;
    fn shell_print(sh: *const c_void, fmt: *const c_char, ...);
    fn shell_error(sh: *const c_void, fmt: *const c_char, ...);
}

const KXTJ3_ADDR: u8 = 0x0E;
const KXTJ3_WHO_AM_I_VAL: u8 = 0x35;
const UART_LINE_CTRL_DTR: u32 = 0x04;

#[repr(C)]
struct Kxtj3Data {
    x_mg: i32,
    y_mg: i32,
    z_mg: i32,
}

fn i2c() -> *const c_void {
    unsafe { board_get_i2c() }
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_whoami(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let mut id: u8 = 0;
    let rc = unsafe { kxtj3_who_am_i(i2c(), KXTJ3_ADDR, &mut id) };
    if rc != 0 {
        unsafe { shell_error(sh, b"I2C error: %d — check wiring\0".as_ptr() as *const c_char, rc); }
        return rc;
    }
    if id == KXTJ3_WHO_AM_I_VAL {
        unsafe { shell_print(sh, b"WHO_AM_I = 0x%02X  OK (KXTJ3-1057 detected)\0".as_ptr() as *const c_char, id as u32); }
    } else {
        unsafe { shell_error(sh, b"WHO_AM_I = 0x%02X  UNEXPECTED (want 0x%02X)\0".as_ptr() as *const c_char, id as u32, KXTJ3_WHO_AM_I_VAL as u32); }
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_read(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
    let rc = unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) };
    if rc != 0 {
        unsafe { shell_error(sh, b"Read failed: %d\0".as_ptr() as *const c_char, rc); }
        return rc;
    }
    unsafe {
        shell_print(sh,
            b"X: %5d mg    Y: %5d mg    Z: %5d mg\0".as_ptr() as *const c_char,
            data.x_mg, data.y_mg, data.z_mg);
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_stream(sh: *const c_void, argc: usize, argv: *const *const c_char) -> i32 {
    let n: i32 = if argc >= 2 {
        unsafe {
            let arg = *argv.add(1);
            let mut val: i32 = 0;
            let mut i = 0usize;
            while *arg.add(i) != 0 {
                val = val * 10 + (*arg.add(i) as i32 - b'0' as i32);
                i += 1;
            }
            val
        }
    } else { 10 };

    if n <= 0 || n > 1000 {
        unsafe { shell_error(sh, b"count must be 1-1000\0".as_ptr() as *const c_char); }
        return -22; // -EINVAL
    }
    unsafe { shell_print(sh, b"Streaming %d readings (200 ms interval)...\0".as_ptr() as *const c_char, n); }
    for i in 0..n {
        let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
        if unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) } == 0 {
            unsafe {
                shell_print(sh,
                    b"[%3d]  X: %5d  Y: %5d  Z: %5d  (mg)\0".as_ptr() as *const c_char,
                    i, data.x_mg, data.y_mg, data.z_mg);
            }
        } else {
            unsafe { shell_error(sh, b"[%3d]  read error\0".as_ptr() as *const c_char, i); }
        }
        unsafe { zephyr::raw::k_msleep(200); }
    }
    unsafe { shell_print(sh, b"Stream done.\0".as_ptr() as *const c_char); }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_range(sh: *const c_void, argc: usize, argv: *const *const c_char) -> i32 {
    if argc < 2 {
        unsafe { shell_error(sh, b"Usage: accel range <2|4|8|16>\0".as_ptr() as *const c_char); }
        return -22;
    }
    let g: i32 = unsafe {
        let arg = *argv.add(1);
        let mut val: i32 = 0;
        let mut i = 0usize;
        while *arg.add(i) != 0 {
            val = val * 10 + (*arg.add(i) as i32 - b'0' as i32);
            i += 1;
        }
        val
    };
    if g != 2 && g != 4 && g != 8 && g != 16 {
        unsafe { shell_error(sh, b"Valid ranges: 2, 4, 8, 16\0".as_ptr() as *const c_char); }
        return -22;
    }
    let rc = unsafe { kxtj3_set_range(i2c(), KXTJ3_ADDR, g as u8) };
    if rc == 0 {
        unsafe { shell_print(sh, b"Range set to +/-%dg\0".as_ptr() as *const c_char, g); }
    } else {
        unsafe { shell_error(sh, b"Failed to set range: %d\0".as_ptr() as *const c_char, rc); }
    }
    rc
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let i2c_dev  = board_get_i2c();
        let usb_uart = board_get_usb_uart();

        if !device_is_ready(i2c_dev) {
            log::error!("I2C device not ready");
            return 0;
        }
        if !device_is_ready(usb_uart) || usb_enable(core::ptr::null()) != 0 {
            log::error!("USB init failed");
            return 0;
        }

        let mut dtr: u32 = 0;
        while dtr == 0 {
            uart_line_ctrl_get(usb_uart, UART_LINE_CTRL_DTR, &mut dtr);
            zephyr::raw::k_msleep(100);
        }
        log::info!("Day 15: USB shell ready");

        if kxtj3_init(i2c_dev, KXTJ3_ADDR) != 0 {
            log::error!("KXTJ3 init failed — check wiring and I2C address");
        } else {
            log::info!("KXTJ3 ready — type 'accel help' for commands");
        }
    }
    0
}
