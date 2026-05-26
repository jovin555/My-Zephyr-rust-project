/* BLE connection callbacks and device pointers for Day 17 (BLE GATT + KXTJ3). */
#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/bluetooth/bluetooth.h>
#include <zephyr/bluetooth/conn.h>
#include <zephyr/usb/usb_device.h>
#include <zephyr/shell/shell.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day17, LOG_LEVEL_INF);

/* Forward declarations of Rust shell/BLE handlers */
extern int  rust_cmd_accel_whoami(const struct shell *sh, size_t argc, char **argv);
extern int  rust_cmd_accel_read(const struct shell *sh, size_t argc, char **argv);
extern int  rust_cmd_accel_cbor(const struct shell *sh, size_t argc, char **argv);
extern int  rust_cmd_accel_stream(const struct shell *sh, size_t argc, char **argv);
extern int  rust_cmd_accel_range(const struct shell *sh, size_t argc, char **argv);
extern void rust_on_connected(struct bt_conn *conn, uint8_t err);
extern void rust_on_disconnected(struct bt_conn *conn, uint8_t reason);

/* BLE connection callbacks */
static void connected(struct bt_conn *conn, uint8_t err)    { rust_on_connected(conn, err); }
static void disconnected(struct bt_conn *conn, uint8_t reason) { rust_on_disconnected(conn, reason); }

BT_CONN_CB_DEFINE(conn_callbacks) = {
    .connected    = connected,
    .disconnected = disconnected,
};

/* Shell commands */
SHELL_STATIC_SUBCMD_SET_CREATE(accel_cmds,
    SHELL_CMD(whoami, NULL, "Read WHO_AM_I register",          rust_cmd_accel_whoami),
    SHELL_CMD(read,   NULL, "Single reading as plain text",    rust_cmd_accel_read),
    SHELL_CMD(cbor,   NULL, "Send one CBOR frame over USB",    rust_cmd_accel_cbor),
    SHELL_CMD(stream, NULL, "Stream CBOR frames: stream <n>",  rust_cmd_accel_stream),
    SHELL_CMD(range,  NULL, "Set range: range <2|4|8|16>",     rust_cmd_accel_range),
    SHELL_SUBCMD_SET_END
);
SHELL_CMD_REGISTER(accel, &accel_cmds, "KXTJ3-1057 accelerometer commands", NULL);

const struct device *board_get_i2c(void)      { return DEVICE_DT_GET(DT_NODELABEL(i2c0)); }
const struct device *board_get_usb_uart(void) { return DEVICE_DT_GET(DT_NODELABEL(cdc_acm_uart0)); }
