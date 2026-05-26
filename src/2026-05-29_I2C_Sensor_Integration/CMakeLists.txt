cmake_minimum_required(VERSION 3.13.1)
find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(2026-05-29_I2C_Sensor_Integration)

target_sources(app PRIVATE src/lib.rs src/board_glue.c)
