#![no_std]

use core::ffi::c_void;

extern "C" {
    fn flash_area_open(id: u8, fa: *mut *const c_void) -> i32;
    fn flash_area_get_device(fa: *const c_void) -> *const c_void;
    fn nvs_mount(fs: *mut NvsFs) -> i32;
    fn nvs_read(fs: *mut NvsFs, id: u16, data: *mut u8, len: usize) -> isize;
    fn nvs_write(fs: *mut NvsFs, id: u16, data: *const u8, len: usize) -> isize;
}

const NVS_ID_BOOT_COUNT: u16 = 1;
const NVS_ID_DEVICE_CFG: u16 = 2;
const STORAGE_PARTITION_ID: u8 = 1; /* FIXED_PARTITION_ID(storage_partition) */

#[repr(C)]
struct NvsFs {
    flash_device: *const c_void,
    offset:       usize,
    sector_size:  u32,
    sector_count: u32,
}

#[repr(C)]
struct DeviceCfg {
    range_g:        u8,
    sample_rate_ms: u16,
    name:           [u8; 16],
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    unsafe {
        let mut fa: *const c_void = core::ptr::null();
        if flash_area_open(STORAGE_PARTITION_ID, &mut fa) != 0 {
            log::error!("Cannot open storage partition");
            return 0;
        }

        let mut fs = NvsFs {
            flash_device: flash_area_get_device(fa),
            offset:       0,
            sector_size:  4096,
            sector_count: 4,
        };

        if nvs_mount(&mut fs) != 0 {
            log::error!("NVS mount failed");
            return 0;
        }
        log::info!("Day 22: NVS ready");

        /* Boot counter */
        let mut boot_count: u32 = 0;
        nvs_read(&mut fs, NVS_ID_BOOT_COUNT,
                 &mut boot_count as *mut u32 as *mut u8, 4);
        boot_count += 1;
        nvs_write(&mut fs, NVS_ID_BOOT_COUNT,
                  &boot_count as *const u32 as *const u8, 4);
        log::info!("Boot count: {}", boot_count);

        /* Config struct */
        let mut cfg = DeviceCfg { range_g: 0, sample_rate_ms: 0, name: [0u8; 16] };
        let rc = nvs_read(&mut fs, NVS_ID_DEVICE_CFG,
                          &mut cfg as *mut DeviceCfg as *mut u8,
                          core::mem::size_of::<DeviceCfg>());
        if rc <= 0 {
            log::info!("First boot — writing default config");
            cfg.range_g = 2;
            cfg.sample_rate_ms = 200;
            let name = b"sensor1\0";
            cfg.name[..name.len()].copy_from_slice(name);
            nvs_write(&mut fs, NVS_ID_DEVICE_CFG,
                      &cfg as *const DeviceCfg as *const u8,
                      core::mem::size_of::<DeviceCfg>());
        } else {
            let name_end = cfg.name.iter().position(|&b| b == 0).unwrap_or(16);
            let name = core::str::from_utf8(&cfg.name[..name_end]).unwrap_or("?");
            log::info!("Loaded config: range=+/-{}g  rate={}ms  name={}",
                cfg.range_g, cfg.sample_rate_ms, name);
        }
    }
    0
}
