#![no_std]

use core::ffi::c_void;

extern "C" {
    fn board_get_usb_uart() -> *const c_void;
    fn device_is_ready(dev: *const c_void) -> bool;
    fn usb_enable(status_cb: *const c_void) -> i32;
    fn uart_line_ctrl_get(dev: *const c_void, ctrl: u32, val: *mut u32) -> i32;
    fn uart_poll_out(dev: *const c_void, ch: u8);

    /* zcbor API */
    fn zcbor_new_encode_state(
        state: *mut ZcborState,
        n_states: usize,
        payload: *mut u8,
        payload_len: usize,
        n_items: usize,
    );
    fn zcbor_map_start_encode(state: *mut ZcborState, max_num: usize) -> bool;
    fn zcbor_map_end_encode(state: *mut ZcborState, max_num: usize) -> bool;
    fn zcbor_tstr_put_term(state: *mut ZcborState, str: *const u8, maxlen: usize) -> bool;
    fn zcbor_int32_put(state: *mut ZcborState, value: i32) -> bool;
    fn zcbor_uint32_put(state: *mut ZcborState, value: u32) -> bool;
}

const UART_LINE_CTRL_DTR: u32 = 0x04;

/* Opaque zcbor state — actual size is larger, we use the stack via ZCBOR_STATE_E in C.
 * Here we replicate enough space for 2 states (encoder + backup). */
#[repr(C)]
struct ZcborState {
    _opaque: [u8; 64],
}

fn send_bytes(usb_uart: *const c_void, data: &[u8]) {
    for &b in data {
        unsafe { uart_poll_out(usb_uart, b); }
    }
    unsafe { uart_poll_out(usb_uart, b'\n'); }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let usb_uart = board_get_usb_uart();
        if !device_is_ready(usb_uart) || usb_enable(core::ptr::null()) != 0 {
            return 0;
        }

        let mut dtr: u32 = 0;
        while dtr == 0 {
            uart_line_ctrl_get(usb_uart, UART_LINE_CTRL_DTR, &mut dtr);
            zephyr::raw::k_msleep(100);
        }
        log::info!("Day 12: CBOR over USB ready");

        let mut cbor_buf = [0u8; 64];
        let mut seq: u32 = 0;

        loop {
            let temp: i32 = 2350 + (seq % 10) as i32;
            let hum: i32  = 60   + (seq % 20) as i32;

            let mut states = [ZcborState { _opaque: [0u8; 64] }; 2];
            zcbor_new_encode_state(
                states.as_mut_ptr(), 2,
                cbor_buf.as_mut_ptr(), cbor_buf.len(), 1,
            );

            let ok = zcbor_map_start_encode(states.as_mut_ptr(), 3)
                && zcbor_tstr_put_term(states.as_mut_ptr(), b"temp\0".as_ptr(), 4)
                && zcbor_int32_put(states.as_mut_ptr(), temp)
                && zcbor_tstr_put_term(states.as_mut_ptr(), b"hum\0".as_ptr(), 3)
                && zcbor_int32_put(states.as_mut_ptr(), hum)
                && zcbor_tstr_put_term(states.as_mut_ptr(), b"seq\0".as_ptr(), 3)
                && zcbor_uint32_put(states.as_mut_ptr(), seq)
                && zcbor_map_end_encode(states.as_mut_ptr(), 3);

            if ok {
                /* Determine encoded length from payload pointer offset */
                let payload_ptr = states[0]._opaque.as_ptr();
                let len = payload_ptr as usize - cbor_buf.as_ptr() as usize;
                send_bytes(usb_uart, &cbor_buf[..len]);
                log::info!("Sent CBOR frame seq={} len={}", seq, len);
            }

            seq += 1;
            zephyr::raw::k_msleep(1000);
        }
    }
}
