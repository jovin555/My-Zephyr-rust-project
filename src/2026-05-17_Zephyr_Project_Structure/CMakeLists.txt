cmake_minimum_required(VERSION 3.13.1)
find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(2026-05-17_Zephyr_Project_Structure)

target_sources(app PRIVATE src/lib.rs)
