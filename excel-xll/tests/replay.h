/* Included by harness.c: the gate deliberately builds one harness translation unit. */
#include <errno.h>
#include <limits.h>
#include <math.h>
#include <stdlib.h>

/* Native result numbers are an ABI, independent of registration order. */
static const char *const native_names[] = {
    "airmass_plane_parallel", "airmass_spherical", "airmass_exponential",
    "refraction_from_apparent", "refraction_from_true", "differential_refraction",
    "refraction_tan_series", "zenith_distance", "parallactic_angle",
    "hour_angle_at_zenith_distance", "observed_magnitude", "extra_atmospheric_magnitude",
    "transmission", "extinction_from_optical_depth", "optical_depth_from_extinction",
    "magnitude_from_flux_ratio", "flux_ratio_from_magnitude", "magnitude_sum",
    "distance_modulus", "distance_from_modulus", "absolute_magnitude",
    "magnitude_per_pixel", "count_rate", "ab_magnitude",
    "flux_density_from_ab", "st_magnitude", "flux_density_from_st",
    "flux_nu_from_lambda", "flux_lambda_from_nu", "plate_scale",
    "angular_size", "size_from_angle", "focal_plane_angle",
    "focal_plane_offset", "diffraction_limit", "signal_to_noise",
    "exposure_time", "limiting_source_rate", "langley_fit",
    "optical_depth_power_law", "angstrom_exponent", "rayleigh_optical_depth",
    "zenith_distance_rate", "parallactic_angle_rate", "magnitude_total",
    "surface_brightness", "apparent_magnitude", "magnitude_error_from_snr",
    "refraction_shell_from_apparent", "refraction_shell_from_true", "signal_to_noise_ccd",
    "exposure_time_ccd", "limiting_source_rate_ccd",
    "dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power",
    "ozone_column_from_dobson", "ozone_optical_depth", "ozone_extinction_magnitude",
    "ozone_cross_section_interpolated", "ozone_optical_depth_from_table",
};
static const char *const row_names[] = {
#define UDF(fn, id, shape, help, args) #fn,
#include "udf_list.h"
#undef UDF
};
static int row_index(const char *name) {
    for (size_t i = 0; i < sizeof(row_names) / sizeof(*row_names); ++i) {
        if (strcmp(name, row_names[i]) == 0) { return (int)i; }
    }
    return -1;
}
/* Settings consumers are excluded from worksheets: cells cannot own their opaque pointer.
   A settings form must still name a declared settings function with a registered plain family. */
static int settings_family(const char *name) {
    size_t length = strlen(name);
    static const char tail[] = "_with";
    size_t suffix = sizeof(tail) - 1;
    if (length <= suffix || strcmp(name + length - suffix, tail) != 0) { return 0; }
    char plain[160];
    (void)snprintf(plain, sizeof(plain), "%.*s", (int)(length - suffix), name);
    if (row_index(plain) < 0) { return 0; }
    FILE *header = fopen("capi/include/ricemath_astroobs_settings.h", "r");
    if (header == NULL) { return 0; }
    char line[2048];
    char declared[160];
    int found = 0;
    while (fgets(line, sizeof(line), header) != NULL) {
        if (sscanf(line, "int32_t rm_astroobs_%159[a-z_0-9](", declared) == 1 &&
            strcmp(name, declared) == 0) { found = 1; break; }
    }
    return fclose(header) == 0 && found;
}
/* The number forms of this language come with their own task. */
static int is_number_form(const char *name) {
    static const char *const tails[] = {"_f32", "_ratio", "_i64"};
    for (size_t i = 0; i < sizeof(tails) / sizeof(*tails); ++i) {
        size_t n = strlen(name);
        size_t m = strlen(tails[i]);
        if (n > m && strcmp(name + n - m, tails[i]) == 0) {
            char plain[160]; (void)snprintf(plain, sizeof(plain), "%.*s", (int)(n - m), name);
            if (row_index(plain) >= 0 || settings_family(plain)) { return 1; }
        }
    }
    return 0;
}
static void coverage(void) {
    FILE *header = fopen("capi/include/ricemath_astroobs.h", "r");
    check(header != NULL, "C header for export coverage");
    if (header == NULL) { return; }
    char line[2048]; char name[128]; unsigned count = 0;
    while (fgets(line, sizeof(line), header) != NULL) {
        if (sscanf(line, "int32_t rm_astroobs_%127[a-z_0-9](", name) != 1 ||
            is_number_form(name) || strcmp(name, "error_kind") == 0) { continue; }
        ++count; char exported[160]; (void)snprintf(exported, sizeof(exported), "rm_astroobs_%s", name);
        int xll_row = row_index(name);
        check(xll_row >= 0, exported);
    }
    check(count == sizeof(row_names) / sizeof(*row_names), "computing C exports match UDFs"); check(fclose(header) == 0, "close C header");
}
#define RP_1 double
#define RP_2 double, double
#define RP_3 double, double, double
#define RP_4 double, double, double, double
#define RP_5 double, double, double, double, double
#define RP_6 double, double, double, double, double, double
#define RP_8 double, double, double, double, double, double, double, double
#define RA_1 a[0]
#define RA_2 RA_1, a[1]
#define RA_3 RA_2, a[2]
#define RA_4 RA_3, a[3]
#define RA_5 RA_4, a[4]
#define RA_6 RA_5, a[5]
#define RA_8 RA_6, a[6], a[7]
#define INVOKE_SCALAR(fn, shape) \
    typedef XLOPER12 *(__stdcall *Function)(RP_##shape); Function call = NULL; \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    double expected = 0; int32_t code = rm_astroobs_##fn(RA_##shape, &expected, NULL); \
    const XLOPER12 *got = call(RA_##shape); \
    if (code == 0) { check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), #fn " C bits"); } \
    return got;
#define RP_S2 RP_2
#define RP_S3 RP_3
#define RP_S4 RP_4
#define RAS_S2 (int32_t)a[0], a[1]
#define RAS_S3 RAS_S2, a[2]
#define RAS_S4 RAS_S3, a[3]
#define INVOKE_SEL(fn, shape) \
    typedef XLOPER12 *(__stdcall *Function)(RP_##shape); Function call = NULL; \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    double expected = 0; int32_t code = rm_astroobs_##fn(RAS_##shape, &expected, NULL); \
    const XLOPER12 *got = call(RA_##shape); \
    if (code == 0) { check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), #fn " C bits"); } \
    return got;
#define INVOKE_S2(fn) INVOKE_SEL(fn, S2)
#define INVOKE_S3(fn) INVOKE_SEL(fn, S3)
#define INVOKE_S4(fn) INVOKE_SEL(fn, S4)
#define RA_S2 RA_2
#define RA_S3 RA_3
#define RA_S4 RA_4
#define INVOKE_1(fn) INVOKE_SCALAR(fn, 1)
#define INVOKE_2(fn) INVOKE_SCALAR(fn, 2)
#define INVOKE_3(fn) INVOKE_SCALAR(fn, 3)
#define INVOKE_4(fn) INVOKE_SCALAR(fn, 4)
#define INVOKE_5(fn) INVOKE_SCALAR(fn, 5)
#define INVOKE_6(fn) INVOKE_SCALAR(fn, 6)
#define INVOKE_8(fn) INVOKE_SCALAR(fn, 8)
static XLOPER12 input_array(XLOPER12 *cells, const double *a, size_t length) {
    for (size_t i = 0; i < length; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = a[i]; }
    XLOPER12 array = {0}; array.xltype = xltypeMulti;
    array.val.array.lparray = cells; array.val.array.rows = 1; array.val.array.columns = (int32_t)length;
    return array;
}
#define INVOKE_T(fn) \
    typedef XLOPER12 *(__stdcall *Function)(XLOPER12 *); Function call = NULL; \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    static XLOPER12 cells[16]; static XLOPER12 array; array = input_array(cells, a, length); \
    double expected = 0; int32_t code = rm_astroobs_##fn(a, length, &expected, NULL); \
    const XLOPER12 *got = call(&array); \
    if (code == 0) { check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), #fn " C bits"); } \
    return got;
#define INVOKE_L(fn) \
    typedef XLOPER12 *(__stdcall *Function)(XLOPER12 *, XLOPER12 *); Function call = NULL; \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    size_t half = (size_t)a[0]; static XLOPER12 cells[16]; static XLOPER12 other[16]; \
    static XLOPER12 x; static XLOPER12 y; x = input_array(cells, a + 1, half); y = input_array(other, a + 1 + half, half); \
    rm_astroobs_line_fit expected = {0}; int32_t code = rm_astroobs_##fn(a + 1, half, a + 1 + half, half, &expected, NULL); \
    const XLOPER12 *got = call(&x, &y); \
    if (code == 0) { check(got->xltype == xltypeMulti && got->val.array.rows == 1 && got->val.array.columns == 2, #fn " shape"); \
        check(bits(got->val.array.lparray[0].val.num) == bits(expected.slope) && bits(got->val.array.lparray[1].val.num) == bits(expected.intercept), #fn " C bits"); } \
    return got;
#define RP_I XLOPER12 *, XLOPER12 *, double
#define RP_D RP_I, double
#define TAIL_I a[2 + nx + ny]
#define TAIL_D TAIL_I, a[3 + nx + ny]
#define INVOKE_TABLE(fn, shape) \
    typedef XLOPER12 *(__stdcall *Function)(RP_##shape); Function call = NULL; \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    size_t nx = (size_t)a[0]; size_t ny = (size_t)a[1]; \
    static XLOPER12 cells[256]; static XLOPER12 other[256]; \
    static XLOPER12 x; static XLOPER12 y; x = input_array(cells, a + 2, nx); y = input_array(other, a + 2 + nx, ny); \
    double expected = 0; int32_t code = rm_astroobs_##fn(a + 2, nx, a + 2 + nx, ny, TAIL_##shape, &expected, NULL); \
    const XLOPER12 *got = call(&x, &y, TAIL_##shape); \
    if (code == 0) { check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), #fn " C bits"); } \
    return got;
#define INVOKE_I(fn) INVOKE_TABLE(fn, I)
#define INVOKE_D(fn) INVOKE_TABLE(fn, D)
#define UDF(fn, id, shape, help, args) \
    static const XLOPER12 *invoke_##fn(HMODULE module, const double *a, size_t length) { \
        (void)length; FARPROC address = symbol(module, "xll_" #fn); \
        if (address == NULL) { return NULL; } INVOKE_##shape(fn) }
#include "udf_list.h"
#undef UDF
static const XLOPER12 *invoke(HMODULE module, const char *name, const double *a, size_t length) {
    static const XLOPER12 *(*const calls[])(HMODULE, const double *, size_t) = {
#define UDF(fn, id, shape, help, args) invoke_##fn,
#include "udf_list.h"
#undef UDF
    };
    int index = row_index(name); return index < 0 ? NULL : calls[index](module, a, length);
}
static uint64_t integer(const char *text, int base, uint64_t limit) {
    char *end = NULL; errno = 0; uint64_t value = strtoull(text, &end, base);
    int valid = errno == 0 && end != text && *end == '\0' && text[0] != '-' && value <= limit;
    check(valid, "integer field"); return valid ? value : 0;
}
static int parse_values(char *field, double *values) {
    if (strcmp(field, "-") == 0) { return 0; }
    int count = 0; char *context = NULL;
    for (const char *word = strtok_r(field, ",", &context); word != NULL; word = strtok_r(NULL, ",", &context)) {
        if (count == 256 || strlen(word) != 16) { return -1; }
        uint64_t value = integer(word, 16, UINT64_MAX);
        memcpy(&values[count], &value, sizeof(value)); ++count;
    }
    return count;
}
static int same_result(const XLOPER12 *got, const double *expected, int count, int status) {
    if (got == NULL) { return 0; }
    if (status != 0) {
        int kind = status & 255;
        return count == 0 && got->xltype == xltypeErr &&
            got->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (count == 1) { return got->xltype == xltypeNum && bits(got->val.num) == bits(expected[0]); }
    if (count != 2 || got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != 2 || got->val.array.lparray == NULL) { return 0; }
    const XLOPER12 *cells = got->val.array.lparray;
    return cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum &&
        bits(cells[0].val.num) == bits(expected[0]) && bits(cells[1].val.num) == bits(expected[1]);
}
typedef struct { unsigned rows, replayed, skipped, differences, valid[61]; } ReplayCounts;
static void replay_row(HMODULE module, char *line, ReplayCounts *counts) {
    char *field[8] = {0}; char *context = NULL; line[strcspn(line, "\r\n")] = '\0';
    for (size_t i = 0; i < 8; ++i) { field[i] = strtok_r(i == 0 ? line : NULL, "\t", &context); }
    check(field[7] != NULL, "result row format"); if (field[7] == NULL) { return; }
    check(strcmp(field[0], "R") == 0, "R tag"); ++counts->rows;
    if (strcmp(field[1], "f32") == 0) { return; }
    check(strcmp(field[1], "f64") == 0, "f64 lane");
    /* Native fixture ids remain stable across binding registration order. */
    unsigned number = (unsigned)integer(field[2], 10, UINT_MAX);
    if (number >= sizeof(native_names) / sizeof(*native_names)) { ++counts->skipped; return; }
    const char *name = native_names[number];
    if (row_index(name) < 0) { ++counts->skipped; return; }
    int status = (int)integer(field[6], 10, INT_MAX);
    double a[256] = {0}; double expected[256] = {0};
    int length = parse_values(field[4], a); int count = parse_values(field[5], expected);
    check(length >= 0 && count >= 0, "hexadecimal result values"); if (length < 0 || count < 0) { return; }
    const XLOPER12 *got = invoke(module, name, a, (size_t)length); ++counts->replayed;
    if (same_result(got, expected, count, status)) { counts->valid[number] += status == 0 ? 1U : 0U; return; }
    if (counts->differences < 10) { fprintf(stderr, "replay difference: %s %s status %d\n", field[3], name, status); }
    ++counts->differences;
}
static void replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL, "open results file"); if (file == NULL) { return; }
    char line[4096]; ReplayCounts counts = {0}; uint64_t end = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { line[strcspn(line, "\r\n")] = '\0'; end = integer(line + 4, 10, UINT_MAX); break; }
        replay_row(module, line, &counts);
    }
    check(!ferror(file), "read results"); check(fclose(file) == 0, "close results");
    check(counts.rows != 0 && end == counts.rows, "END result count"); check(counts.differences == 0, "replay differences");
    for (size_t i = 0; i < sizeof(native_names) / sizeof(*native_names); ++i) { if (row_index(native_names[i]) >= 0) { check(counts.valid[i] != 0, native_names[i]); } }
    printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total rows)\n", counts.replayed, counts.skipped, counts.differences, counts.rows);
}
/* tests/data/spectrum.tsv, read in place: each row goes through the XLL function at relative 1e-13. */
static double selector_code(const char *name) {
    static const char *const keys[] = {"radio", "optical", "relativistic", "ciddor", "peck", "edlen"};
    static const double codes[] = {0, 1, 2, 0, 1, 2};
    for (size_t i = 0; i < sizeof(keys) / sizeof(*keys); ++i) { if (strcmp(name, keys[i]) == 0) { return codes[i]; } }
    return 3;
}
/* The input list of one spectrum row: the selector first when the function has one. */
static size_t spectrum_inputs(char *const field[6], double in[3]) {
    const double a[3] = {strtod(field[2], NULL), strtod(field[3], NULL), strtod(field[4], NULL)};
    if (strcmp(field[0], "k_correction_power_law") == 0) { in[0] = a[0]; in[1] = a[1]; return 2; }
    if (strcmp(field[0], "log10_nu_l_nu") == 0) { in[0] = a[0]; in[1] = a[1]; in[2] = a[2]; return 3; }
    in[0] = selector_code(field[1]); in[1] = a[0];
    if (strcmp(field[0], "velocity_from_wavelength") == 0) { in[2] = a[1]; return 3; }
    return 2;
}
static int spectrum_same(const XLOPER12 *got, double want) {
    if (got == NULL || got->xltype != xltypeNum) { return 0; }
    double scale = fabs(want); double diff = fabs(got->val.num - want);
    return diff <= 1e-13 * scale || diff < 1e-27;
}
static unsigned spectrum_row(HMODULE module, char *line) {
    char *field[6] = {0}; char *context = NULL;
    for (size_t i = 0; i < 6; ++i) { field[i] = strtok_r(i == 0 ? line : NULL, "\t", &context); }
    check(field[5] != NULL, "spectrum row format"); if (field[5] == NULL) { return 0; }
    double in[3] = {0, 0, 0}; size_t length = spectrum_inputs(field, in);
    if (spectrum_same(invoke(module, field[0], in, length), strtod(field[5], NULL))) { return 0; }
    fprintf(stderr, "spectrum difference: %s %s\n", field[0], field[1]); return 1;
}
static void spectrum_replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL, "open spectrum.tsv"); if (file == NULL) { return; }
    char line[1024]; unsigned rows = 0; unsigned differences = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        line[strcspn(line, "\r\n")] = '\0'; ++rows; differences += spectrum_row(module, line);
    }
    check(!ferror(file), "read spectrum.tsv"); check(fclose(file) == 0, "close spectrum.tsv");
    check(rows > 100, "spectrum rows"); check(differences == 0, "spectrum differences");
    printf("XLL spectrum replay: %u rows, %u differences\n", rows, differences);
}
/* One invalid input for each of the 16 dust and spectrum functions: #NUM!, as in the other functions. */
static void dust_spectrum_invalid(HMODULE module) {
    const double nan_value = (double)NAN;
    const struct { const char *name; double a[4]; size_t length; } cases[] = {
        {"dust_extinction_ratio", {99, 0.55, 3.1, 0}, 3}, {"dust_extinction_coefficient", {99, 0.55, 3.1, 0}, 3},
        {"dust_extinction_magnitude", {99, 0.55, 3.1, 0.1}, 4}, {"flux_corrected_for_extinction", {nan_value, 1, 0, 0}, 2},
        {"colour_excess_from_line_ratio", {-1, 2.86, 2.5, 3.6}, 4}, {"stellar_colour_excess", {0.5, -1, 0, 0}, 2},
        {"air_refractivity", {99, 5000, 0, 0}, 2}, {"air_wavelength_from_vacuum", {99, 5000, 0, 0}, 2},
        {"vacuum_wavelength_from_air", {99, 5000, 0, 0}, 2}, {"velocity_from_redshift", {99, 0.1, 0, 0}, 2},
        {"redshift_from_velocity", {99, 100, 0, 0}, 2}, {"velocity_from_wavelength", {99, 5000, 5000, 0}, 3},
        {"line_width_km_s", {-1, 5000, 0, 0}, 2}, {"line_width_intrinsic", {1, 3, 0, 0}, 2},
        {"k_correction_power_law", {-2, 1, 0, 0}, 2}, {"log10_nu_l_nu", {-1, 5000, 100, 0}, 3},
    };
    for (size_t i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
        const XLOPER12 *got = invoke(module, cases[i].name, cases[i].a, cases[i].length);
        check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum, cases[i].name);
    }
    /* A selector that is not a whole number never reaches the C library. */
    typedef XLOPER12 *(__stdcall *Selected)(double, double);
    Selected call = NULL; FARPROC address = symbol(module, "xll_air_refractivity");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call != NULL) {
        const XLOPER12 *got = call(1.5, 5000);
        check(got->xltype == xltypeErr && got->val.err == xlerrNum, "selector not whole");
    }
}
