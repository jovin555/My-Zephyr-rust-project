/* Work queue + timer static objects require C macros.
 * Rust handlers are declared as extern "C" and called from here.
 */
#include <zephyr/kernel.h>
#include <zephyr/drivers/gpio.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day23, LOG_LEVEL_INF);

static const struct gpio_dt_spec led = GPIO_DT_SPEC_GET(DT_ALIAS(led0), gpios);

extern void rust_toggle_handler(struct k_work *work);
extern void rust_status_handler(struct k_work *work);

static struct k_work          toggle_work;
static struct k_work_delayable status_work;

static void timer_cb(struct k_timer *timer)
{
    k_work_submit(&toggle_work);
}

K_TIMER_DEFINE(led_timer, timer_cb, NULL);

int board_gpio_init(void)
{
    if (!gpio_is_ready_dt(&led)) return -ENODEV;
    return gpio_pin_configure_dt(&led, GPIO_OUTPUT_INACTIVE);
}

void board_work_init(void)
{
    k_work_init(&toggle_work, rust_toggle_handler);
    k_timer_start(&led_timer, K_SECONDS(1), K_SECONDS(1));
    k_work_init_delayable(&status_work, rust_status_handler);
    k_work_schedule(&status_work, K_SECONDS(3));
}

void board_reschedule_status(void) { k_work_reschedule(&status_work, K_SECONDS(3)); }
const struct gpio_dt_spec *board_get_led(void) { return &led; }
