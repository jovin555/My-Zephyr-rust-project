#include <zephyr/device.h>
#include <zephyr/devicetree.h>

const struct device *board_get_usb_uart(void)
{
    return DEVICE_DT_GET(DT_NODELABEL(cdc_acm_uart0));
}
