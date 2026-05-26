#include <zephyr/drivers/gpio.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day9, LOG_LEVEL_INF);

static const struct gpio_dt_spec led = GPIO_DT_SPEC_GET(DT_ALIAS(led0), gpios);
static const struct gpio_dt_spec btn = GPIO_DT_SPEC_GET(DT_ALIAS(sw0),  gpios);
static struct gpio_callback btn_cb;

/* Forward declaration of Rust interrupt handler */
extern void rust_btn_handler(const struct device *dev,
                             struct gpio_callback *cb, uint32_t pins);

int board_gpio_init(void)
{
    if (!gpio_is_ready_dt(&led) || !gpio_is_ready_dt(&btn)) {
        return -ENODEV;
    }
    gpio_pin_configure_dt(&led, GPIO_OUTPUT_INACTIVE);
    gpio_pin_configure_dt(&btn, GPIO_INPUT);
    gpio_pin_interrupt_configure_dt(&btn, GPIO_INT_EDGE_TO_ACTIVE);
    gpio_init_callback(&btn_cb, rust_btn_handler, BIT(btn.pin));
    gpio_add_callback(btn.port, &btn_cb);
    return 0;
}

const struct gpio_dt_spec *board_get_led(void) { return &led; }
const struct gpio_dt_spec *board_get_btn(void) { return &btn; }
