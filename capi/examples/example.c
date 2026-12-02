/* C99 example; tools/gate.sh compares its output with docs/c-api.md. */
#include "ricemath_astroobs.h"

#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    const double airmass[] = {1.0, 1.5, 2.0, 2.5};
    const double magnitude[] = {10.15, 10.225, 10.3, 10.375};
    double out = 0.0;
    float out32 = 0.0f;
    rm_astroobs_line_fit line = {0.0, 0.0};
    rm_astroobs_error_detail detail;
    int32_t code;

    if (rm_astroobs_airmass_spherical(1.2, 758, &out, NULL) != 0) { return 1; }
    (void) printf("airmass_spherical: %.12g\n", out);
    if (rm_astroobs_airmass_exponential(1.2, 758, &out, NULL) != 0) { return 1; }
    (void) printf("airmass_exponential: %.12g\n", out);
    if (rm_astroobs_refraction_from_apparent(0.5, 1.000293, &out, NULL) != 0) { return 1; }
    (void) printf("refraction_from_apparent: %.12g\n", out);
    if (rm_astroobs_langley_fit(airmass, 4, magnitude, 4, &line, NULL) != 0) { return 1; }
    (void) printf("langley_fit: slope %.12g intercept %.12g\n", line.slope, line.intercept);
    if (rm_astroobs_ab_magnitude(3631, &out, NULL) != 0) { return 1; }
    (void) printf("ab_magnitude: %.12g\n", out);
    if (rm_astroobs_exposure_time(10, 100, 20, 0.01, 5, 25, &out, NULL) != 0) { return 1; }
    (void) printf("exposure_time: %.12g\n", out);
    if (rm_astroobs_airmass_spherical_f32(1.2f, 758.0f, &out32, NULL) != 0) { return 1; }
    (void) printf("airmass_spherical_f32: %.6g\n", (double) out32);
    code = rm_astroobs_airmass_spherical(0.5, 0, &out, &detail);
    (void) printf("error: code %" PRId32 " kind %" PRId32 " %s position %" PRId32 " (%s)\n",
                  code, rm_astroobs_error_kind(code), rm_astroobs_error_kind_name(code),
                  code / 256 - 1, detail.field);
    return code == 513 ? 0 : 1;
}
