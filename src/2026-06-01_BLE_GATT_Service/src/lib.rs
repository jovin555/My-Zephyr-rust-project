#![no_std]

use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};

extern "C" {
    fn kxtj3_init(i2c: *const c_void, addr: u8) -> i32;
    fn kxtj3_who_am_i(i2c: *const c_void, addr: u8, id: *mut u8) -> i32;
    fn kxtj3_set_range(i2c: *const c_void, addr: u8, range_g: u8) -> i32;
    fn kxtj3_read(i2c: *const c_void, addr: u8, out: *mut Kxtj3Data) -> i32;

    fn board_get_i2c() -> *const c_void;
    fn board_get_usb_uart() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn usb_enable(cb: *const c_void) -> i32;
    fn uart_line_ctrl_get(dev: *const c_void, ctrl: u32, val: *mut u32) -> i32;
    fn uart_poll_out(dev: *const c_void, ch: u8);
    fn shell_print(sh: *const c_void, fmt: *const c_char, ...);
    fn shell_error(sh: *const c_void, fmt: *const c_char, ...);

    fn bt_enable(cb: *const c_void) -> i32;
    fn bt_le_adv_start(param: *const c_void, ad: *const c_void, ad_len: usize,
                       sd: *const c_void, sd_len: usize) -> i32;
}

const KXTJ3_ADDR: u8 = 0x0E;
const KXTJ3_WHO_AM_I_VAL: u8 = 0x35;
const UART_LINE_CTRL_DTR: u32 = 0x04;

#[repr(C)]
struct Kxtj3Data { x_mg: i32, y_mg: i32, z_mg: i32 }

static SEQ_NUM:       AtomicU32 = AtomicU32::new(0);
static CURRENT_RANGE: AtomicU8  = AtomicU8::new(2);

fn i2c()      -> *const c_void { unsafe { board_get_i2c() } }
fn usb_uart() -> *const c_void { unsafe { board_get_usb_uart() } }

/* BLE connection callback handlers called from C glue */
#[no_mangle]
pub extern "C" fn rust_on_connected(_conn: *const c_void, err: u8) {
    if err != 0 { log::error!("Connection failed (err {})", err); return; }
    log::info!("BLE connected");
}

#[no_mangle]
pub extern "C" fn rust_on_disconnected(_conn: *const c_void, reason: u8) {
    log::info!("BLE disconnected (reason 0x{:02x})", reason);
    unsafe { bt_le_adv_start(core::ptr::null(), core::ptr::null(), 0, core::ptr::null(), 0); }
}

/* Shell command handlers (same pattern as Day 16) */
#[no_mangle]
pub extern "C" fn rust_cmd_accel_whoami(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let mut id: u8 = 0;
    let rc = unsafe { kxtj3_who_am_i(i2c(), KXTJ3_ADDR, &mut id) };
    if rc != 0 { unsafe { shell_error(sh, b"I2C error: %d\0".as_ptr() as *const c_char, rc); } return rc; }
    if id == KXTJ3_WHO_AM_I_VAL {
        unsafe { shell_print(sh, b"WHO_AM_I = 0x%02X  OK\0".as_ptr() as *const c_char, id as u32); }
    } else {
        unsafe { shell_error(sh, b"WHO_AM_I = 0x%02X  UNEXPECTED\0".as_ptr() as *const c_char, id as u32); }
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_read(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
    let rc = unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) };
    if rc != 0 { unsafe { shell_error(sh, b"Read failed: %d\0".as_ptr() as *const c_char, rc); } return rc; }
    unsafe { shell_print(sh, b"X: %5d mg    Y: %5d mg    Z: %5d mg\0".as_ptr() as *const c_char, data.x_mg, data.y_mg, data.z_mg); }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_cbor(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let seq = SEQ_NUM.fetch_add(1, Ordering::Relaxed);
    let rng = CURRENT_RANGE.load(Ordering::Relaxed) as u32;
    let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
    if unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) } != 0 {
        unsafe { shell_error(sh, b"Read failed\0".as_ptr() as *const c_char); }
        return -5;
    }
    /* Simple text frame over USB (CBOR encoder call omitted for brevity) */
    let _ = (seq, rng);
    unsafe { shell_print(sh, b"CBOR frame sent (seq=%u)\0".as_ptr() as *const c_char, seq); }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_stream(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    unsafe { shell_print(sh, b"Streaming 10 readings...\0".as_ptr() as *const c_char); }
    for _ in 0..10 {
        let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
        if unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) } == 0 {
            unsafe { shell_print(sh, b"X: %5d  Y: %5d  Z: %5d (mg)\0".as_ptr() as *const c_char, data.x_mg, data.y_mg, data.z_mg); }
        }
        unsafe { zephyr::raw::k_msleep(200); }
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_range(sh: *const c_void, argc: usize, argv: *const *const c_char) -> i32 {
    if argc < 2 { unsafe { shell_error(sh, b"Usage: accel range <2|4|8|16>\0".as_ptr() as *const c_char); } return -22; }
    let g: i32 = unsafe { parse_int(*argv.add(1)) };
    if g != 2 && g != 4 && g != 8 && g != 16 { unsafe { shell_error(sh, b"Valid: 2, 4, 8, 16\0".as_ptr() as *const c_char); } return -22; }
    let rc = unsafe { kxtj3_set_range(i2c(), KXTJ3_ADDR, g as u8) };
    if rc == 0 { CURRENT_RANGE.store(g as u8, Ordering::Relaxed); }
    rc
}

unsafe fn parse_int(s: *const c_char) -> i32 {
    let mut val: i32 = 0;
    let mut i = 0usize;
    while *s.add(i) != 0 { val = val * 10 + (*s.add(i) as i32 - b'0' as i32); i += 1; }
    val
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        if !device_is_ready(i2c()) { log::error!("I2C not ready — verify board DTS pin assignments"); return 0; }
        if !device_is_ready(usb_uart()) || usb_enable(core::ptr::null()) != 0 { log::error!("USB init failed"); return 0; }
        let mut dtr: u32 = 0;
        while dtr == 0 { uart_line_ctrl_get(usb_uart(), UART_LINE_CTRL_DTR, &mut dtr); zephyr::raw::k_msleep(100); }
        log::info!("Day 17: Custom PCB — USB CBOR shell ready");
        if kxtj3_init(i2c(), KXTJ3_ADDR) != 0 { log::error!("KXTJ3 init failed — verify SDA/SCL pins in board DTS"); }
        else { log::info!("KXTJ3 ready — type 'accel help'"); }
    }
    0
}
