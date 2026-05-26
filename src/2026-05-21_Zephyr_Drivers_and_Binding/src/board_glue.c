#include <zephyr/device.h>
#include <zephyr/devicetree.h>

const struct device *board_get_uart0(void)
{
    return DEVICE_DT_GET(DT_NODELABEL(uart0));
}
