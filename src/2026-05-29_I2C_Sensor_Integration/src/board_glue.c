#include <zephyr/device.h>
#include <zephyr/devicetree.h>

const struct device *board_get_bme280(void)
{
    return DEVICE_DT_GET_ANY(bosch_bme280);
}
