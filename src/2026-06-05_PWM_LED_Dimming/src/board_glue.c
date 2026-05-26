#include <zephyr/drivers/pwm.h>

static const struct pwm_dt_spec pwm_led = PWM_DT_SPEC_GET(DT_ALIAS(pwm_led0));

const struct pwm_dt_spec *board_get_pwm_led(void) { return &pwm_led; }
