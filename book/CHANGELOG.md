# Book Changelog — Embedded Firmware with Zephyr RTOS

All notable changes to the book manuscript are recorded here.
Format: newest revision at the top.

---

## v2.0 — 2026-05-26

### Changed — Rust conversion (all 24 projects)

- All 24 example projects converted from C to **Rust** using Zephyr 4.4 `CONFIG_RUST=y`
- Each project's `src/main.c` replaced by `src/lib.rs` as the active build target
- `src/main.c` is retained in every project for reference but is excluded from all `CMakeLists.txt`
- Projects that require compile-time Device Tree macros (`DEVICE_DT_GET`, `GPIO_DT_SPEC_GET`,
  `ADC_DT_SPEC_GET`, `PWM_DT_SPEC_GET`, `K_THREAD_DEFINE`, `K_MSGQ_DEFINE`, `K_TIMER_DEFINE`,
  `SHELL_CMD_REGISTER`, `BT_CONN_CB_DEFINE`) include a thin `src/board_glue.c` shim;
  18 of 24 projects use this pattern. 6 pure-Rust projects (Days 1, 2, 4, 5, 7, 22) need no shim.
- `CONFIG_RUST=y` added as the first line of every `prj.conf`
- All CMakeLists.txt updated: `target_sources(app PRIVATE src/lib.rs [src/board_glue.c])`
- All per-project README.md files updated with new "Source files" table showing lib.rs, board_glue.c, and main.c roles
- Root README.md updated: description now notes Rust, quick-start updated, repository structure section revised
- `Docs/Zephyr_Workspace_Setup.md` — new Rust toolchain setup section added
- All 24 Learning Documents updated with Rust code equivalents alongside C examples

### Technical details

- Entry point: `#[no_mangle] pub extern "C" fn main() -> i32` in every `src/lib.rs`
- All Zephyr C API calls made via `extern "C"` FFI blocks with `unsafe {}`
- `#![no_std]` throughout; `log` crate used for structured logging backed by `CONFIG_LOG`
- `kxtj3.c` driver kept as C (Days 15, 16, capstone); called from Rust via `extern "C"` FFI
- Shared state uses `core::sync::atomic::{AtomicU32, AtomicU8}` in place of C globals
- C-compatible structs use `#[repr(C)]` (e.g., `SensorValue`, `AdcSequence`, `NvsFs`, `PmStateInfo`)

---

## v1.3 — 2026-05-24

### Added
- **Setup 1 — The Zephyr SDK Toolchain** — what the SDK is (not the OS),
  directory structure (`gnu/arm-zephyr-eabi/`, `cmake/`, `hosttools/`),
  cross-compiler naming breakdown (`arm-zephyr-eabi-gcc` = GCC 14.3.0),
  build-time vs flash-time tools table, SDK version compatibility explained,
  how CMake finds the SDK via `~/.cmake/packages/Zephyr-sdk/`
- **Setup 2 — Zephyr Workspace and Folder Structure** — west workspace layout
  (`zephyr/`, `modules/`, `bootloader/mcuboot/`, `tools/`), key subdirectories
  inside `myworkspace/zephyr/` (`arch/`, `boards/`, `drivers/`, `dts/`,
  `include/`, `kernel/`, `subsys/`, `samples/`), "folders you use most" table,
  how `find_package(Zephyr)` connects your app to the OS build, `west.yml`
  pinning explained
- Both chapters added to book.md (between "Before You Begin" and Day 1),
  added to README.md table, PDFs generated

---

## v1.2 — 2026-05-24

### Added
- **Days 25–27 Capstone Project** — wireless sensor node combining BME280 I2C,
  BLE GATT notifications, NVS persistence, and System OFF sleep
  - Day 25: BME280 sensor read + NVS boot counter and last-reading persistence
  - Day 26: BLE GATT environmental service with temperature and humidity
    characteristics, custom 128-bit UUIDs, notify support
  - Day 27: timed sleep loop (`CONFIG_PM=y`), System OFF pattern,
    GPIO wake-up, current consumption table
- **Appendix A — Troubleshooting** — common build errors (SDK version, Python
  version, `west` not found, device tree issues, undefined BLE symbols) and
  runtime errors (USB permissions, serial garbage, usage fault, I2C EIO,
  BLE not advertising, NVS full)
- **Appendix B — Glossary** — 17 terms defined: ADC, BLE, CBOR, CDC-ACM,
  DTS, GATT, GPIO, I2C, ISR, Kconfig, NVS, PPK2, PWM, SDK, SPI,
  System OFF, West, Work Queue

### Changed
- Updated "Next topic" section at the end of Day 24 to reference the
  capstone rather than abstract future topics

---

## v1.1 — 2026-05-24

### Added
- **Pre-Day 1 Setup Guide** — hardware checklist, Python 3.12 venv setup,
  `west init` / `west update`, SDK 1.0.1 install, session activation
  commands, quick verify step, and common setup troubleshooting tips.
  Links to `Docs/Zephyr_Workspace_Setup.md` for full details.
- **Error handling section in Day 6** — `int ret` pattern, negative errno
  convention, error code reference table (`-ENODEV`, `-EINVAL`, `-EIO`,
  `-EBUSY`, `-ENOMEM`, `-ETIMEDOUT`)
- **Stack sizing guidance in Day 8** — table of typical stack sizes
  (512 B to 8192 B by use case), `k_thread_stack_space_get` example,
  `CONFIG_THREAD_ANALYZER` tip, priority inversion and deadlock notes
- **Day 17 — BLE GATT Services** (new chapter replacing Day 17 repeat):
  custom 128-bit UUID definitions, `BT_GATT_SERVICE_DEFINE`, read
  callbacks, CCC descriptor, `bt_gatt_notify`, prj.conf requirements,
  phone verification steps with nRF Connect app

### Fixed
- `gpio_pin_configure_dt` return value not checked (Day 9)
- `usb_enable` return value not checked (Day 11)
- `sensor_sample_fetch` return value not checked (Day 14)
- All three now use `int ret` with `if (ret < 0)` guard and `LOG_ERR`

### Changed
- Day 17 content: replaced "KXTJ3 CBOR Accelerometer on Custom PCB"
  (duplicate of Day 16 material) with "BLE GATT Services" chapter

---

## v1.0 — 2026-05-24

### Added
- Initial manuscript created from 24 daily learning documents
- Chapter headings converted from `# 2026-MM-DD - Title` format to
  `# Day N — Title` for clean Leanpub rendering
- "Example folder" sections converted to clickable GitHub links pointing
  to `https://github.com/jovin555/My-Zephyr-rust-project/tree/master/src/...`
- Cover image prepared: `Zephyr_cover_leanpub.png` at 2100×3000 px
  (300 PPI) for Leanpub upload
- `RELEASE_NOTES.md` created listing what's included and known limitations

### Structure
- 24 chapters (Days 1–24)
- Topics: Zephyr intro, build system, Device Tree, Kconfig, threads,
  GPIO/interrupts, custom PCB, USB CDC-ACM, CBOR, shell, I2C, BLE,
  SPI flash, ADC, PWM, NVS, work queues, power management

---

## Files in this folder

| File                        | Description                                 |
|-----------------------------|---------------------------------------------|
| `book.md`                   | Master manuscript (Leanpub Markdown)        |
| `book.pdf`                  | Generated PDF (pandoc + weasyprint)         |
| `RELEASE_NOTES.md`          | Public-facing release notes per version     |
| `CHANGELOG.md`              | Internal revision history (this file)       |
| `Zephyr_cover_leanpub.png`  | Cover for Leanpub (2100×3000 px)           |
| `Zephyr_cover.pdf`          | Original cover source                       |
| `Zephyr_cover-1.png`        | Cover extracted from PDF (intermediate)     |
| `Cover.pdf`                 | Earlier cover draft                         |
| `learningzehyrrtos-preview.pdf` | Leanpub preview PDF (generated by Leanpub) |
