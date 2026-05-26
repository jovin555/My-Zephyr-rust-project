#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/adc.h>

/* ADC_DT_SPEC_GET requires compile-time DT access, so we expose the
 * adc_dt_spec via a C function pointer. */
static const struct adc_dt_spec adc_ch =
    ADC_DT_SPEC_GET(DT_PATH(zephyr_user));

const struct adc_dt_spec *board_get_adc_ch(void) { return &adc_ch; }
