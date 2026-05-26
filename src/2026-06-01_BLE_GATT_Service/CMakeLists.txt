cmake_minimum_required(VERSION 3.13.1)

# Pick up the local boards/ directory so west finds my_custom_board
set(BOARD_ROOT ${CMAKE_CURRENT_SOURCE_DIR})

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(2026-06-01_KXTJ3_CBOR_Custom_PCB)

target_sources(app PRIVATE
    src/lib.rs
    src/board_glue.c
    drivers/kxtj3/kxtj3.c
)

target_include_directories(app PRIVATE drivers/kxtj3)
