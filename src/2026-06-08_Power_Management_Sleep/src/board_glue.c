#include <zephyr/drivers/gpio.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day24, LOG_LEVEL_INF);

static const struct gpio_dt_spec led = GPIO_DT_SPEC_GET(DT_ALIAS(led0), gpios);
static const struct gpio_dt_spec btn = GPIO_DT_SPEC_GET(DT_ALIAS(sw0),  gpios);

int board_gpio_init(void)
{
    if (!gpio_is_ready_dt(&led) || !gpio_is_ready_dt(&btn)) return -ENODEV;
    gpio_pin_configure_dt(&led, GPIO_OUTPUT_INACTIVE);
    gpio_pin_configure_dt(&btn, GPIO_INPUT);
    return 0;
}

const struct gpio_dt_spec *board_get_led(void) { return &led; }
const struct gpio_dt_spec *board_get_btn(void) { return &btn; }
