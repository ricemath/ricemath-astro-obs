/* Batch ABI: exact scalar bits, invalid-row isolation and null argument checks. */
#include "ricemath_astroobs_batch.h"
#include <assert.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

typedef int32_t (*Scalar)(double, double *, rm_astroobs_error_detail *);
typedef int32_t (*Batch)(const double *, size_t, double *, rm_astroobs_error_detail *);

static int32_t scalar_airmass(double value, double *out, rm_astroobs_error_detail *detail) {
    return rm_astroobs_airmass_plane_parallel(value, out, detail);
}

static int32_t scalar_magnitude(double value, double *out, rm_astroobs_error_detail *detail) {
    return rm_astroobs_observed_magnitude(12.0, 0.1, value, out, detail);
}

static int32_t scalar_snr(double value, double *out, rm_astroobs_error_detail *detail) {
    return rm_astroobs_signal_to_noise(value, 1.0, 1.0, 1.0, 1.0, 1.0, out, detail);
}

static int32_t batch_magnitude(const double *values, size_t n, double *out,
                               rm_astroobs_error_detail *detail) {
    double magnitude[200] = {0.0};
    double coefficient[200] = {0.0};
    for (size_t i = 0; i < n; ++i) {
        magnitude[i] = 12.0;
        coefficient[i] = 0.1;
    }
    return rm_astroobs_observed_magnitude_batch(magnitude, coefficient, values, n, out, detail);
}

static int32_t batch_snr(const double *values, size_t n, double *out,
                        rm_astroobs_error_detail *detail) {
    double ones[200] = {0.0};
    for (size_t i = 0; i < n; ++i) {
        ones[i] = 1.0;
    }
    return rm_astroobs_signal_to_noise_batch(values, ones, ones, ones, ones, ones, n, out, detail);
}

static uint64_t bits(double value) {
    uint64_t result = 0;
    memcpy(&result, &value, sizeof(result));
    return result;
}

static void good_rows(Scalar scalar, Batch batch, size_t n) {
    double inputs[200] = {0.0};
    double out[200] = {0.0};
    rm_astroobs_error_detail detail;
    for (size_t i = 0; i < n; ++i) {
        inputs[i] = 0.5;
    }
    assert(batch(inputs, n, out, &detail) == 0);
    assert(detail.code == 0);
    for (size_t i = 0; i < n; ++i) {
        double expected = 0.0;
        assert(scalar(inputs[i], &expected, NULL) == 0);
        assert(bits(out[i]) == bits(expected));
    }
}

static void bad_row(Scalar scalar, Batch batch, double bad) {
    double inputs[65] = {0.0};
    double out[65] = {0.0};
    rm_astroobs_error_detail detail;
    rm_astroobs_error_detail plain;
    double ignored = 0.0;
    for (size_t i = 0; i < 65; ++i) {
        inputs[i] = 0.5;
    }
    inputs[40] = bad;
    const int32_t expected_code = scalar(bad, &ignored, &plain);
    assert(expected_code != 0);
    assert(batch(inputs, 65, out, &detail) == expected_code);
    assert((detail.set & RM_ASTROOBS_DETAIL_INDEX) != 0);
    assert(detail.index == 40);
    assert(strcmp(detail.field, plain.field) == 0);
    assert(strcmp(detail.reason, plain.reason) == 0);
    for (size_t i = 0; i < 65; ++i) {
        if (i == 40) {
            assert(isnan(out[i]));
        } else {
            double expected = 0.0;
            assert(scalar(inputs[i], &expected, NULL) == 0);
            assert(bits(out[i]) == bits(expected));
        }
    }
}

static void null_arguments(void) {
    const double one[1] = {1.0};
    double out[1] = {7.0};
    assert(rm_astroobs_airmass_plane_parallel_batch(NULL, 1, out, NULL) != 0);
    assert(rm_astroobs_airmass_plane_parallel_batch(one, 1, NULL, NULL) != 0);
    for (size_t i = 0; i < 3; ++i) {
        const double *inputs[3] = {one, one, one};
        inputs[i] = NULL;
        assert(rm_astroobs_observed_magnitude_batch(inputs[0], inputs[1], inputs[2], 1,
                                                   out, NULL) != 0);
    }
    for (size_t i = 0; i < 6; ++i) {
        const double *inputs[6] = {one, one, one, one, one, one};
        inputs[i] = NULL;
        assert(rm_astroobs_signal_to_noise_batch(inputs[0], inputs[1], inputs[2], inputs[3],
                                               inputs[4], inputs[5], 1, out, NULL) != 0);
    }
    assert(rm_astroobs_observed_magnitude_batch(one, one, one, 1, NULL, NULL) != 0);
    assert(rm_astroobs_signal_to_noise_batch(one, one, one, one, one, one, 1, NULL, NULL) != 0);
    assert(bits(out[0]) == bits(7.0));
}

int main(void) {
    const size_t lengths[] = {0, 1, 63, 64, 65, 200};
    const Scalar scalars[] = {scalar_airmass, scalar_magnitude, scalar_snr};
    const Batch batches[] = {rm_astroobs_airmass_plane_parallel_batch, batch_magnitude, batch_snr};
    const double invalid[] = {NAN, INFINITY, -1.0};
    for (size_t f = 0; f < 3; ++f) {
        for (size_t n = 0; n < 6; ++n) {
            good_rows(scalars[f], batches[f], lengths[n]);
        }
        for (size_t i = 0; i < 3; ++i) {
            bad_row(scalars[f], batches[f], invalid[i]);
        }
    }
    null_arguments();
    return 0;
}
