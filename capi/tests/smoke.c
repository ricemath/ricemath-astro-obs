/* C99 ABI smoke test: the fixed release 0.1 function set, in both precisions. */
#include "ricemath_astroobs.h"

#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

static unsigned int checks;
static int failed;

static void check(int ok, const char *text)
{
    ++checks;
    if (!ok) {
        (void) fprintf(stderr, "FAILED: %s\n", text);
        failed = 1;
    }
}

#define CHECK(x) check((x), #x)
#define BETWEEN(x, low, high) CHECK((x) >= (low) && (x) <= (high))
#define FUNCTION_(name, suffix) rm_astroobs_ ## name ## suffix
#define FUNCTION(name, suffix) FUNCTION_(name, suffix)

/* Initialize each result so a success that forgets to write it also fails. */
#define OK(T, S, name, ...) { \
    out = (T) NAN; \
    CHECK(FUNCTION(name, S)(__VA_ARGS__, &out, NULL) == 0); \
    CHECK(isfinite(out)); \
}
#define ERROR(T, S, code, name, ...) { \
    out = (T) -12345; \
    CHECK(FUNCTION(name, S)(__VA_ARGS__, &out, NULL) == (code)); \
    BETWEEN(out, (T) -12345, (T) -12345); \
}

#define VALID(T, S) { \
    T out; \
    OK(T, S, airmass_plane_parallel, (T) 0); \
    BETWEEN(out, (T) 1, (T) 1); \
    OK(T, S, airmass_spherical, (T) 0, (T) 758); \
    BETWEEN(out, (T) 1, (T) 1); \
    OK(T, S, refraction_from_apparent, (T) 0, (T) 1.000293); \
    BETWEEN(out, (T) 0, (T) 0); \
    OK(T, S, transmission, (T) 0, (T) 2); \
    BETWEEN(out, (T) 1, (T) 1); \
    OK(T, S, focal_plane_offset, (T) 0, (T) 2); \
    BETWEEN(out, (T) 0, (T) 0); \
    OK(T, S, observed_magnitude, (T) 12.5, (T) 0.3, (T) 2.0); \
    OK(T, S, extra_atmospheric_magnitude, (T) 12.5, (T) 0.3, (T) 2.0); \
    OK(T, S, extinction_from_optical_depth, (T) 0.2); \
    OK(T, S, optical_depth_from_extinction, (T) 0.3); \
    OK(T, S, magnitude_from_flux_ratio, (T) 2.0); \
    OK(T, S, flux_ratio_from_magnitude, (T) 1.5); \
    OK(T, S, magnitude_sum, (T) 12.0, (T) 13.0); \
    OK(T, S, distance_modulus, (T) 100.0); \
    OK(T, S, distance_from_modulus, (T) 5.0); \
    OK(T, S, absolute_magnitude, (T) 12.0, (T) 100.0); \
    OK(T, S, magnitude_per_pixel, (T) 20.0, (T) 0.25); \
    OK(T, S, count_rate, (T) 12.0, (T) 25.0); \
    OK(T, S, ab_magnitude, (T) 1.0); \
    OK(T, S, flux_density_from_ab, (T) 12.0); \
    OK(T, S, st_magnitude, (T) 1e-15); \
    OK(T, S, flux_density_from_st, (T) 12.0); \
    OK(T, S, flux_nu_from_lambda, (T) 1e-15, (T) 5500.0); \
    OK(T, S, flux_lambda_from_nu, (T) 1.0, (T) 5500.0); \
    OK(T, S, plate_scale, (T) 1000.0); \
    OK(T, S, angular_size, (T) 1.0, (T) 1000.0); \
    OK(T, S, size_from_angle, (T) 0.1, (T) 1000.0); \
    OK(T, S, focal_plane_angle, (T) -1.0, (T) 1000.0); \
    OK(T, S, diffraction_limit, (T) 5.5e-7, (T) 8.2); \
    OK(T, S, signal_to_noise, (T) 4.0, (T) 0.0, (T) 0.0, (T) 0.0, (T) 1.0, (T) 1.0); \
    OK(T, S, exposure_time, (T) 10.0, (T) 100.0, (T) 20.0, (T) 0.01, (T) 5.0, (T) 25.0); \
    OK(T, S, limiting_source_rate, (T) 2.0, (T) 1.0, (T) 0.0, (T) 0.0, (T) 0.0, (T) 1.0); \
    OK(T, S, airmass_exponential, (T) 0.5, (T) 758.0); \
    OK(T, S, refraction_from_true, (T) 0.5, (T) 1.000293); \
    OK(T, S, differential_refraction, (T) 0.5, (T) 1.000293, (T) 1.0003); \
    OK(T, S, refraction_tan_series, (T) 0.5, (T) 1.0, (T) 0.0); \
    OK(T, S, zenith_distance, (T) 0.3, (T) 0.5, (T) 0.7); \
    OK(T, S, parallactic_angle, (T) 0.3, (T) 0.5, (T) 0.7); \
    OK(T, S, hour_angle_at_zenith_distance, (T) 0.3, (T) 0.5, (T) 0.7); \
    OK(T, S, optical_depth_power_law, (T) 0.2, (T) 700.0, (T) 500.0, (T) 1.3); \
    OK(T, S, angstrom_exponent, (T) 0.2, (T) 500.0, (T) 0.1, (T) 700.0); \
    OK(T, S, rayleigh_optical_depth, (T) 0.1, (T) 400.0, (T) 500.0, (T) 90000.0, (T) 101325.0); \
    OK(T, S, zenith_distance_rate, (T) 0.3, (T) 0.5, (T) 0.7); \
    OK(T, S, parallactic_angle_rate, (T) 0.3, (T) 0.5, (T) 0.7); \
    OK(T, S, surface_brightness, (T) 12, (T) 1); \
    OK(T, S, apparent_magnitude, (T) 5, (T) 10); \
    OK(T, S, magnitude_error_from_snr, (T) 10); \
    OK(T, S, refraction_shell_from_apparent, (T) 0.5, (T) 1.000293, (T) 758); \
    OK(T, S, refraction_shell_from_true, (T) 0.5, (T) 1.000293, (T) 758); \
    OK(T, S, signal_to_noise_ccd, (T) 100, (T) 1, (T) 0, (T) 2, (T) 1, (T) 10, (T) 100, (T) 60); \
    OK(T, S, exposure_time_ccd, (T) 10, (T) 100, (T) 1, (T) 0, (T) 2, (T) 1, (T) 10, (T) 100); \
    OK(T, S, limiting_source_rate_ccd, (T) 10, (T) 60, (T) 1, (T) 0, (T) 2, (T) 1, (T) 10, (T) 100); \
    { const T magnitudes[] = {(T) 12, (T) 13}; \
      OK(T, S, magnitude_total, magnitudes, 2); \
      ERROR(T, S, 257, magnitude_total, magnitudes, 0); \
      ERROR(T, S, 259, magnitude_total, NULL, 0); \
      CHECK(FUNCTION(magnitude_total, S)(magnitudes, 2, NULL, NULL) == 771); } \
}

#define SCALAR_ERRORS(T, S) { \
    T out; \
    ERROR(T, S, 257, airmass_plane_parallel, (T) -1); \
    ERROR(T, S, 513, airmass_spherical, (T) 0.5, (T) 0); \
    ERROR(T, S, 769, differential_refraction, (T) 0.5, (T) 1.000293, (T) 0.5); \
    ERROR(T, S, 769, zenith_distance, (T) 0.3, (T) 0.5, (T) 2); \
    ERROR(T, S, 2, refraction_from_apparent, (T) 1.2, (T) 1.5); \
    ERROR(T, S, 2, parallactic_angle, (T) 0, (T) 0.5, (T) 0.5); \
    ERROR(T, S, 769, exposure_time, (T) 2, (T) 4, (T) -1, (T) 0, (T) 0, (T) 1); \
    CHECK(FUNCTION(airmass_plane_parallel, S)((T) 0, NULL, NULL) == 515); \
    CHECK(FUNCTION(airmass_spherical, S)((T) 0, (T) 758, NULL, NULL) == 771); \
    CHECK(FUNCTION(zenith_distance, S)((T) 0.3, (T) 0.5, (T) 0.7, NULL, NULL) == 1027); \
    CHECK(FUNCTION(signal_to_noise, S)((T) 4, (T) 0, (T) 0, (T) 0, (T) 1, (T) 1, NULL, NULL) == 1795); \
}

#define FIT_ERROR(S, code, a, al, m, ml) { \
    CHECK(FUNCTION(langley_fit, S)(a, al, m, ml, &line, NULL) == (code)); \
    BETWEEN(line.slope, -12345, -12345); \
    BETWEEN(line.intercept, -23456, -23456); \
}

#define FIT(T, S, L) { \
    const T airmass[] = {(T) 1, (T) 2}; \
    const T magnitude[] = {(T) 12.5, (T) 13, (T) 13.5}; \
    const T constant[] = {(T) 1.5, (T) 1.5}; \
    L line = {(T) -12345, (T) -23456}; \
    CHECK(FUNCTION(langley_fit, S)(airmass, 2, magnitude, 2, &line, NULL) == 0); \
    BETWEEN(line.slope, (T) 0.5, (T) 0.5); \
    BETWEEN(line.intercept, (T) 12, (T) 12); \
    line.slope = (T) -12345; \
    line.intercept = (T) -23456; \
    FIT_ERROR(S, 769, airmass, 2, magnitude, 3); \
    FIT_ERROR(S, 257, airmass, 1, magnitude, 1); \
    FIT_ERROR(S, 2, constant, 2, magnitude, 2); \
    FIT_ERROR(S, 257, airmass, 0, magnitude, 0); \
    FIT_ERROR(S, 771, airmass, 2, NULL, 2); \
    CHECK(FUNCTION(langley_fit, S)(airmass, 2, magnitude, 2, NULL, NULL) == 1283); \
    CHECK(FUNCTION(langley_fit, S)(NULL, 0, NULL, 0, NULL, NULL) == 259); \
}

static void valid_f64(void) { VALID(double, ); }
static void valid_f32(void) { VALID(float, _f32); }
static void errors_f64(void) { SCALAR_ERRORS(double, ); }
static void errors_f32(void) { SCALAR_ERRORS(float, _f32); }
static void fit_f64(void) { FIT(double, , rm_astroobs_line_fit); }
static void fit_f32(void) { FIT(float, _f32, rm_astroobs_line_fit_f32); }

static void layouts(void)
{
    CHECK(sizeof(rm_astroobs_line_fit) == 16);
    CHECK(offsetof(rm_astroobs_line_fit, intercept) == 8);
    CHECK(sizeof(rm_astroobs_line_fit_f32) == 8);
    CHECK(offsetof(rm_astroobs_line_fit_f32, intercept) == 4);
}

static void details(void)
{
    rm_astroobs_error_detail d;
    double out = -12345;
    const unsigned char *bytes = (const unsigned char *) &d;
    size_t i;
    int zero = 1;
    CHECK(sizeof(d) == 208);
    CHECK(offsetof(rm_astroobs_error_detail, code) == 0);
    CHECK(offsetof(rm_astroobs_error_detail, set) == 4);
    CHECK(offsetof(rm_astroobs_error_detail, expected) == 8);
    CHECK(offsetof(rm_astroobs_error_detail, found) == 16);
    CHECK(offsetof(rm_astroobs_error_detail, index) == 24);
    CHECK(offsetof(rm_astroobs_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_astroobs_error_detail, found_value) == 40);
    CHECK(offsetof(rm_astroobs_error_detail, field) == 48);
    CHECK(offsetof(rm_astroobs_error_detail, reason) == 80);
    (void) memset(&d, 0x55, sizeof d);
    CHECK(rm_astroobs_airmass_spherical(0.5, 0, &out, &d) == 513);
    CHECK(d.code == 513);
    CHECK(d.set == 0);
    CHECK(strcmp(d.field, "radius_ratio") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    BETWEEN(out, -12345, -12345);
    CHECK(rm_astroobs_airmass_spherical(0.5, 0, &out, NULL) == 513);
    BETWEEN(out, -12345, -12345);
    CHECK(rm_astroobs_airmass_spherical(0, 758, &out, &d) == 0);
    for (i = 0; i < sizeof d; ++i) {
        if (bytes[i] != 0) { zero = 0; }
    }
    CHECK(zero);
}

static void metadata(void)
{
    CHECK(rm_astroobs_error_kind(769) == 1);
    CHECK(strcmp(rm_astroobs_error_kind_name(0), "ok") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(515), "null_pointer") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(4), "panic") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(5), "unknown_error") == 0);
    CHECK(strcmp(rm_astroobs_error_kind_name(99), "unknown") == 0);
    CHECK(rm_astroobs_version()[0] != '\0');
}

int main(void)
{
    layouts();
    valid_f64();
    valid_f32();
    errors_f64();
    errors_f32();
    fit_f64();
    fit_f32();
    details();
    metadata();
    (void) printf("%u checks\n", checks);
    return failed;
}
