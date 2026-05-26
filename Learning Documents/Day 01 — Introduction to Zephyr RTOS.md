# Day 1 — Introduction to Zephyr RTOS

## Goal
Learn what Zephyr is, why it exists, and how it differs from other embedded RTOS options.

## What you will learn
- What Zephyr RTOS is and its core use cases
- How Zephyr supports multiple architectures and boards
- The difference between Zephyr application code and Zephyr kernel/SDK
- The role of West, CMake, Kconfig, and Device Tree in Zephyr

## Overview
Zephyr is a small, scalable real-time operating system for embedded devices. It is designed for constrained hardware and supports a wide range of microcontrollers, sensors, networking stacks, and boards.

### Key concepts
- **Kernel**: task scheduling, threads, synchronization, and timers
- **Subsystems**: networking, file systems, Bluetooth, sensor frameworks
- **Build system**: Zephyr uses CMake and West to manage projects and dependencies
- **Configuration**: Kconfig controls compile-time features and board-specific settings
- **Device Tree**: describes hardware peripherals and pin mappings

## Why this matters
Understanding these concepts helps you read Zephyr examples, choose the right board and SDK, and avoid common mistakes when starting a new project.

## Practice tasks
1. Inspect the Zephyr repository or samples to identify core directories: `zephyr/kernel`, `zephyr/subsys`, `zephyr/samples`.
2. Compare Zephyr to a bare-metal project: note what Zephyr provides out of the box.
3. Make a list of one board and one feature you want to explore next.

## Example folder
View the complete source code on GitHub: [src/2026-05-16_Introduction_to_Zephyr_RTOS](https://github.com/jovin555/My-Zephyr-rust-project/tree/master/src/2026-05-16_Introduction_to_Zephyr_RTOS)

## Next topic
Tomorrow, we will explore Zephyr project structure and the build system in depth.
---

## Rust note

All examples in this course are written in Rust using Zephyr 4.4's `CONFIG_RUST=y` support. The Rust entry point for every project is `src/lib.rs`. The original C version (`src/main.c`) is kept for reference.

**Day 1 Rust entry point (`src/lib.rs`):**
```rust
#![no_std]

#[no_mangle]
pub extern "C" fn main() -> i32 {
    zephyr::printk!("Hello Zephyr! This is Day 1 of learning Zephyr.\n");
    loop {
        unsafe { zephyr::raw::k_msleep(1000); }
    }
}
```

Key points:
- `#![no_std]` — no Rust standard library (embedded target)
- `#[no_mangle] pub extern "C" fn main()` — Zephyr's kernel calls this after init
- `zephyr::printk!` — macro from the `zephyr` crate, maps to Zephyr's `printk()`
- `unsafe { zephyr::raw::k_msleep(1000) }` — calls the Zephyr C API via FFI; `unsafe` is required
