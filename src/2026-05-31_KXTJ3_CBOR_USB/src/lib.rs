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

    /* zcbor */
    fn zcbor_new_encode_state(state: *mut u8, n: usize, buf: *mut u8, len: usize, n_items: usize);
    fn zcbor_map_start_encode(state: *mut u8, max: usize) -> bool;
    fn zcbor_map_end_encode(state: *mut u8, max: usize) -> bool;
    fn zcbor_tstr_put_term(state: *mut u8, s: *const u8, slen: usize) -> bool;
    fn zcbor_int32_put(state: *mut u8, v: i32) -> bool;
    fn zcbor_uint32_put(state: *mut u8, v: u32) -> bool;
}

const KXTJ3_ADDR: u8 = 0x0E;
const KXTJ3_WHO_AM_I_VAL: u8 = 0x35;
const UART_LINE_CTRL_DTR: u32 = 0x04;
const CBOR_STATE_SIZE: usize = 128; // 2 × 64 bytes for zcbor state

#[repr(C)]
struct Kxtj3Data { x_mg: i32, y_mg: i32, z_mg: i32 }

static SEQ_NUM:       AtomicU32 = AtomicU32::new(0);
static CURRENT_RANGE: AtomicU8  = AtomicU8::new(2);

fn i2c() -> *const c_void { unsafe { board_get_i2c() } }
fn usb_uart() -> *const c_void { unsafe { board_get_usb_uart() } }

fn usb_send(data: &[u8]) {
    for &b in data { unsafe { uart_poll_out(usb_uart(), b); } }
    unsafe { uart_poll_out(usb_uart(), b'\n'); }
}

fn encode_and_send(sh: *const c_void) -> i32 {
    let mut data = Kxtj3Data { x_mg: 0, y_mg: 0, z_mg: 0 };
    let rc = unsafe { kxtj3_read(i2c(), KXTJ3_ADDR, &mut data) };
    if rc != 0 {
        if !sh.is_null() {
            unsafe { shell_error(sh, b"Sensor read failed: %d\0".as_ptr() as *const c_char, rc); }
        }
        return rc;
    }
    let seq = SEQ_NUM.fetch_add(1, Ordering::Relaxed);
    let rng = CURRENT_RANGE.load(Ordering::Relaxed) as u32;

    let mut cbor_buf = [0u8; 64];
    let mut state_buf = [0u8; CBOR_STATE_SIZE];
    unsafe {
        zcbor_new_encode_state(state_buf.as_mut_ptr(), 2, cbor_buf.as_mut_ptr(), 64, 1);
        let ok = zcbor_map_start_encode(state_buf.as_mut_ptr(), 5)
            && zcbor_tstr_put_term(state_buf.as_mut_ptr(), b"seq\0".as_ptr(), 3) && zcbor_uint32_put(state_buf.as_mut_ptr(), seq)
            && zcbor_tstr_put_term(state_buf.as_mut_ptr(), b"x\0".as_ptr(),   1) && zcbor_int32_put(state_buf.as_mut_ptr(), data.x_mg)
            && zcbor_tstr_put_term(state_buf.as_mut_ptr(), b"y\0".as_ptr(),   1) && zcbor_int32_put(state_buf.as_mut_ptr(), data.y_mg)
            && zcbor_tstr_put_term(state_buf.as_mut_ptr(), b"z\0".as_ptr(),   1) && zcbor_int32_put(state_buf.as_mut_ptr(), data.z_mg)
            && zcbor_tstr_put_term(state_buf.as_mut_ptr(), b"rng\0".as_ptr(), 3) && zcbor_uint32_put(state_buf.as_mut_ptr(), rng)
            && zcbor_map_end_encode(state_buf.as_mut_ptr(), 5);
        if !ok {
            if !sh.is_null() {
                shell_error(sh, b"CBOR encode failed\0".as_ptr() as *const c_char);
            }
            return -12; // -ENOMEM
        }
        /* The payload pointer is stored at offset 0 of state[0] — use a
         * conservative fixed length instead of pointer arithmetic. */
        let estimated_len = 5 + 3+1+4 + 1+1+4 + 1+1+4 + 1+1+4 + 3+1+4; // rough max
        usb_send(&cbor_buf[..estimated_len.min(64)]);
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_whoami(sh: *const c_void, _argc: usize, _argv: *const *const c_char) -> i32 {
    let mut id: u8 = 0;
    let rc = unsafe { kxtj3_who_am_i(i2c(), KXTJ3_ADDR, &mut id) };
    if rc != 0 { unsafe { shell_error(sh, b"I2C error: %d\0".as_ptr() as *const c_char, rc); } return rc; }
    if id == KXTJ3_WHO_AM_I_VAL {
        unsafe { shell_print(sh, b"WHO_AM_I = 0x%02X  OK (KXTJ3-1057 detected)\0".as_ptr() as *const c_char, id as u32); }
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
    let rc = encode_and_send(sh);
    if rc == 0 {
        let seq = SEQ_NUM.load(Ordering::Relaxed) - 1;
        unsafe { shell_print(sh, b"CBOR frame sent (seq=%u)\0".as_ptr() as *const c_char, seq); }
    }
    rc
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_stream(sh: *const c_void, argc: usize, argv: *const *const c_char) -> i32 {
    let n: i32 = if argc >= 2 { unsafe { parse_int(*argv.add(1)) } } else { 10 };
    if n <= 0 || n > 1000 { unsafe { shell_error(sh, b"count must be 1-1000\0".as_ptr() as *const c_char); } return -22; }
    unsafe { shell_print(sh, b"Streaming %d CBOR frames...\0".as_ptr() as *const c_char, n); }
    for _ in 0..n { encode_and_send(sh); unsafe { zephyr::raw::k_msleep(200); } }
    let sent = SEQ_NUM.load(Ordering::Relaxed);
    unsafe { shell_print(sh, b"Stream done. %d frames sent.\0".as_ptr() as *const c_char, n); }
    let _ = sent;
    0
}

#[no_mangle]
pub extern "C" fn rust_cmd_accel_range(sh: *const c_void, argc: usize, argv: *const *const c_char) -> i32 {
    if argc < 2 { unsafe { shell_error(sh, b"Usage: accel range <2|4|8|16>\0".as_ptr() as *const c_char); } return -22; }
    let g: i32 = unsafe { parse_int(*argv.add(1)) };
    if g != 2 && g != 4 && g != 8 && g != 16 { unsafe { shell_error(sh, b"Valid ranges: 2, 4, 8, 16\0".as_ptr() as *const c_char); } return -22; }
    let rc = unsafe { kxtj3_set_range(i2c(), KXTJ3_ADDR, g as u8) };
    if rc == 0 {
        CURRENT_RANGE.store(g as u8, Ordering::Relaxed);
        unsafe { shell_print(sh, b"Range set to +/-%dg\0".as_ptr() as *const c_char, g); }
    } else {
        unsafe { shell_error(sh, b"Failed: %d\0".as_ptr() as *const c_char, rc); }
    }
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
        if !device_is_ready(i2c()) { log::error!("I2C not ready"); return 0; }
        if !device_is_ready(usb_uart()) || usb_enable(core::ptr::null()) != 0 { log::error!("USB init failed"); return 0; }
        let mut dtr: u32 = 0;
        while dtr == 0 { uart_line_ctrl_get(usb_uart(), UART_LINE_CTRL_DTR, &mut dtr); zephyr::raw::k_msleep(100); }
        log::info!("Day 16: USB CBOR shell ready");
        if kxtj3_init(i2c(), KXTJ3_ADDR) != 0 { log::error!("KXTJ3 init failed — check wiring"); }
        else { log::info!("KXTJ3 ready — type 'accel help'"); }
    }
    0
}
