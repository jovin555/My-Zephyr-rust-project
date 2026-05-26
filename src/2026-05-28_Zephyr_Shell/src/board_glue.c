#include <zephyr/drivers/gpio.h>
#include <zephyr/shell/shell.h>
#include <zephyr/logging/log.h>

LOG_MODULE_REGISTER(day13, LOG_LEVEL_INF);

static const struct gpio_dt_spec led = GPIO_DT_SPEC_GET(DT_ALIAS(led0), gpios);

/* Forward declarations of Rust shell handlers */
extern int rust_cmd_ping(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_led_on(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_led_off(const struct shell *sh, size_t argc, char **argv);
extern int rust_cmd_read_temp(const struct shell *sh, size_t argc, char **argv);

/* GPIO helpers callable from Rust */
int board_led_init(void)
{
    if (!gpio_is_ready_dt(&led)) {
        return -ENODEV;
    }
    return gpio_pin_configure_dt(&led, GPIO_OUTPUT_INACTIVE);
}

int board_led_set(int on)  { return gpio_pin_set_dt(&led, on); }

/* Shell command tree */
SHELL_STATIC_SUBCMD_SET_CREATE(led_cmds,
    SHELL_CMD(on,  NULL, "Turn LED on",  rust_cmd_led_on),
    SHELL_CMD(off, NULL, "Turn LED off", rust_cmd_led_off),
    SHELL_SUBCMD_SET_END
);

SHELL_STATIC_SUBCMD_SET_CREATE(read_cmds,
    SHELL_CMD(temp, NULL, "Read temperature", rust_cmd_read_temp),
    SHELL_SUBCMD_SET_END
);

SHELL_CMD_REGISTER(ping, NULL,       "Reply with pong", rust_cmd_ping);
SHELL_CMD_REGISTER(led,  &led_cmds,  "LED control",     NULL);
SHELL_CMD_REGISTER(read, &read_cmds, "Read sensors",    NULL);
