#include <zephyr/device.h>
#include <zephyr/devicetree.h>

#define FLASH_NODE DT_NODELABEL(w25q)

const struct device *board_get_flash(void)
{
    return DEVICE_DT_GET(FLASH_NODE);
}
