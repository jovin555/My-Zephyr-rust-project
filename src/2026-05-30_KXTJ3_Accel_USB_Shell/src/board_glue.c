/* Shell command registration and device pointers for Day 15 (KXTJ3 USB Shell). */
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/usb/usb_device.h>
#include <zephyr/drivers/uart.h>
#include <zephyr/shell/shell.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day15, LOG_LEVEL_INF);

/* Forward declarations of Rust shell handlers */
extern int rust_cmd_accel_whoami(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_accel_read(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_accel_stream(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_accel_range(const struct shell *sh, size_t argc, char **argv);

SHELL_STATIC_SUBCMD_SET_CREATE(accel_cmds,
    SHELL_CMD(whoami, NULL, "Read WHO_AM_I register",          rust_cmd_accel_whoami),
    SHELL_CMD(read,   NULL, "Read X Y Z in mg",                rust_cmd_accel_read),
    SHELL_CMD(stream, NULL, "Stream readings: stream <count>", rust_cmd_accel_stream),
    SHELL_CMD(range,  NULL, "Set range: range <2|4|8|16>",     rust_cmd_accel_range),
    SHELL_SUBCMD_SET_END
);

SHELL_CMD_REGISTER(accel, &accel_cmds, "KXTJ3-1057 accelerometer commands", NULL);

const struct device *board_get_i2c(void)   { return DEVICE_DT_GET(DT_NODELABEL(i2c0)); }
const struct device *board_get_usb_uart(void) { return DEVICE_DT_GET(DT_NODELABEL(cdc_acm_uart0)); }
