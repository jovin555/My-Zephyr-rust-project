#include <zephyr/device.h>
#include <zephyr/devicetree.h>

/* Expose device pointers to Rust without requiring DT macros in Rust code. */
const struct device *board_get_uart0(void)
{
    return DEVICE_DT_GET(DT_NODELABEL(uart0));
}
