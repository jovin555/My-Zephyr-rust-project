/* BLE connection callbacks for Day 18. Rust functions handle the events. */
#include <zephyr/bluetooth/bluetooth.h>
#include <zephyr/bluetooth/conn.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day18, LOG_LEVEL_INF);

extern void rust_on_connected(struct bt_conn *conn, uint8_t err);
extern void rust_on_disconnected(struct bt_conn *conn, uint8_t reason);

static void connected(struct bt_conn *conn, uint8_t err)       { rust_on_connected(conn, err); }
static void disconnected(struct bt_conn *conn, uint8_t reason) { rust_on_disconnected(conn, reason); }

BT_CONN_CB_DEFINE(conn_callbacks) = {
    .connected    = connected,
    .disconnected = disconnected,
};
