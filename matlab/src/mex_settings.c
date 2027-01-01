/* MEX gateway of the settings record: [value, block, err] = mex(op, block, a, b, ...).
 * The block is a uint8 array that the caller holds; an operation that changes it returns a new one.
 * The C library parses the text; the m-files read files and the environment only. */
#include "mex.h"
#include "ricemath_astroobs_settings.h"
#include <stdio.h>
#include <string.h>

typedef void (*with_fn)(void);
typedef int32_t (*with1)(const uint8_t *, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with2)(const uint8_t *, double, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with3)(const uint8_t *, double, double, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with5)(const uint8_t *, double, double, double, double, double, double *,
                         rm_astroobs_error_detail *);

static void fail(int32_t code, const rm_astroobs_error_detail *detail, mxArray **plhs)
{
    const char *fields[] = {"status", "kind_name", "field", "reason", "line"};
    mxArray *err = mxCreateStructMatrix(1, 1, 5, fields);
    mxSetField(err, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(err, 0, "kind_name", mxCreateString(rm_astroobs_error_kind_name(code)));
    mxSetField(err, 0, "field", mxCreateString(detail->field));
    mxSetField(err, 0, "reason", mxCreateString(detail->reason));
    const double line = ((detail->set & RM_ASTROOBS_DETAIL_INDEX) != 0) ? (double)detail->index : 0.0;
    mxSetField(err, 0, "line", mxCreateDoubleScalar(line));
    mxDestroyArray(plhs[2]);
    plhs[2] = err;
}

static char *text_arg(const mxArray *arg)
{
    if (!mxIsChar(arg)) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "a text argument is needed");
    }
    return mxArrayToString(arg);
}

static double number_arg(const mxArray *arg)
{
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxGetNumberOfElements(arg) != 1) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "each number argument must be one real double");
    }
    return mxGetScalar(arg);
}

static mxArray *copy_block(const mxArray *block)
{
    if (!mxIsUint8(block) || mxGetNumberOfElements(block) < rm_astroobs_settings_size()) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "not a settings block");
    }
    return mxDuplicateArray(block);
}

#include "mex_settings_extra.h"

static int32_t with_call(const char *name, const uint8_t *block, const double *v, int n, double *out,
                         rm_astroobs_error_detail *d)
{
    struct { const char *name; with_fn fn; int n; } table[] = {
#define W(f, k) {#f, (with_fn)(void (*)(void))rm_astroobs_##f##_with, k}
        W(ab_magnitude, 1), W(flux_density_from_ab, 1), W(st_magnitude, 1),
        W(flux_density_from_st, 1), W(air_refractivity, 1), W(air_wavelength_from_vacuum, 1),
        W(vacuum_wavelength_from_air, 1), W(velocity_from_redshift, 1),
        W(redshift_from_velocity, 1), W(velocity_from_wavelength, 2), W(dust_extinction_ratio, 1),
        W(dust_extinction_coefficient, 1), W(dust_extinction_magnitude, 2),
        W(stellar_colour_excess, 1), W(rayleigh_optical_depth, 5), W(dawes_limit, 1),
        W(seeing_fwhm_fried, 2), W(seeing_fwhm_power, 3),
#undef W
    };
    for (size_t k = 0; k < sizeof table / sizeof table[0]; k++) {
        if (strcmp(table[k].name, name) != 0) {
            continue;
        }
        if (table[k].n != n) {
            mexErrMsgIdAndTxt("ricemath:astroobs:argument", "wrong number of arguments for %s", name);
        }
        switch (n) {
        case 1: return ((with1)table[k].fn)(block, v[0], out, d);
        case 2: return ((with2)table[k].fn)(block, v[0], v[1], out, d);
        case 3: return ((with3)table[k].fn)(block, v[0], v[1], v[2], out, d);
        default: return ((with5)table[k].fn)(block, v[0], v[1], v[2], v[3], v[4], out, d);
        }
    }
    mexErrMsgIdAndTxt("ricemath:astroobs:argument", "no settings form for %s", name);
    return 0;
}

static void scalar_result(mxArray **result, double value)
{
    mxDestroyArray(*result);
    *result = mxCreateDoubleScalar(value);
}

static int32_t with_numbers(int nrhs, const mxArray *prhs[], mxArray **result,
                            rm_astroobs_error_detail *detail)
{
    double v[5] = {0.0};
    const int n = nrhs - 3;
    if (nrhs < 4 || n > 5) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "one to five numbers are needed");
    }
    mxArray *block = copy_block(prhs[1]);
    for (int k = 0; k < n; k++) { v[k] = number_arg(prhs[3 + k]); }
    char *name = text_arg(prhs[2]);
    double out = 0.0;
    const int32_t status = with_call(name, (const uint8_t *)mxGetData(block), v, n, &out, detail);
    mxFree(name);
    mxDestroyArray(block);
    scalar_result(result, out);
    return status;
}

static int32_t named_result(const uint8_t *p, const char *key, mxArray **result,
                            rm_astroobs_error_detail *detail)
{
    char buffer[64];
    size_t length = 0;
    const int32_t status = rm_astroobs_settings_get_named(p, key, buffer, sizeof buffer - 1,
                                                         &length, detail);
    buffer[length < sizeof buffer ? length : sizeof buffer - 1] = '\0';
    mxDestroyArray(*result);
    *result = mxCreateString(buffer);
    return status;
}

static int32_t env_var_result(uint8_t *p, const char *key, const mxArray *arg,
                              mxArray **result, rm_astroobs_error_detail *detail)
{
    char *value = text_arg(arg);
    int32_t applied = 0;
    const int32_t status = rm_astroobs_settings_apply_env_var(p, key, value, &applied, detail);
    mxFree(value);
    mxDestroyArray(*result);
    *result = mxCreateLogicalScalar(applied != 0);
    return status;
}

static int32_t edit_settings(const char *op, int nrhs, const mxArray *prhs[],
                             mxArray **result, rm_astroobs_error_detail *detail)
{
    uint8_t *p = (uint8_t *)mxGetData(result[1]);
    char *a = text_arg(prhs[2]);
    int32_t status = 0;
    if (strcmp(op, "get") == 0) {
        double value = 0.0;
        status = rm_astroobs_settings_get(p, a, &value, detail);
        scalar_result(&result[0], value);
    } else if (strcmp(op, "get_named") == 0) {
        status = named_result(p, a, &result[0], detail);
    } else if (strcmp(op, "set") == 0 && nrhs == 4) {
        status = rm_astroobs_settings_set(p, a, number_arg(prhs[3]), detail);
    } else if (strcmp(op, "set_named") == 0 && nrhs == 4) {
        char *b = text_arg(prhs[3]);
        status = rm_astroobs_settings_set_named(p, a, b, detail);
        mxFree(b);
    } else if (strcmp(op, "apply_env_var") == 0 && nrhs == 4) {
        status = env_var_result(p, a, prhs[3], &result[0], detail);
    } else if (strcmp(op, "apply_yaml") == 0 || strcmp(op, "apply_env_text") == 0) {
        size_t count = 0;
        status = (op[6] == 'y') ? rm_astroobs_settings_apply_yaml(p, a, &count, detail)
                                : rm_astroobs_settings_apply_env_text(p, a, &count, detail);
        scalar_result(&result[0], (double)count);
    } else {
        mxFree(a);
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "unknown operation");
    }
    mxFree(a);
    return status;
}

static int32_t yaml_result(const uint8_t *p, mxArray **result, rm_astroobs_error_detail *detail)
{
    size_t capacity = 4096;
    size_t length = 0;
    for (;;) {
        char *buffer = (char *)mxCalloc(capacity + 1, 1);
        const int32_t status = rm_astroobs_settings_write_yaml(p, buffer, capacity, &length, detail);
        if (status == 0) {
            buffer[length] = '\0';
            mxDestroyArray(*result);
            *result = mxCreateString(buffer);
            mxFree(buffer);
            return status;
        }
        mxFree(buffer);
        if ((detail->set & RM_ASTROOBS_DETAIL_EXPECTED) == 0 || detail->expected <= capacity) {
            return status;
        }
        capacity = (size_t)detail->expected;
        memset(detail, 0, sizeof *detail);
    }
}

static int32_t read_settings(const char *op, const mxArray *block, mxArray **result,
                             rm_astroobs_error_detail *detail)
{
    const uint8_t *p = (const uint8_t *)mxGetData(block);
    if (strcmp(op, "yaml") == 0) { return yaml_result(p, result, detail); }
    if (strcmp(op, "fingerprint") == 0) {
        uint64_t value = 0;
        char text[24];
        const int32_t status = rm_astroobs_settings_fingerprint(p, &value, detail);
        (void)snprintf(text, sizeof text, "%016llx", (unsigned long long)value);
        mxDestroyArray(*result);
        *result = mxCreateString(text);
        return status;
    }
    if (strcmp(op, "validate") == 0) { return rm_astroobs_settings_validate(p, detail); }
    mexErrMsgIdAndTxt("ricemath:astroobs:argument", "unknown operation");
    return 0;
}

static int32_t settings_operation(const char *op, int nrhs, const mxArray *prhs[],
                                  mxArray *plhs[], rm_astroobs_error_detail *detail)
{
    if (strcmp(op, "align") == 0) {
        scalar_result(&plhs[0], (double)rm_astroobs_settings_align());
        return 0;
    }
    if (strcmp(op, "key_count") == 0) {
        scalar_result(&plhs[0], (double)rm_astroobs_settings_key_count());
        return 0;
    }
    if (strcmp(op, "size") == 0) {
        scalar_result(&plhs[0], (double)rm_astroobs_settings_size());
        return 0;
    }
    if (strcmp(op, "info") == 0 && nrhs == 3) {
        return settings_info(prhs[2], &plhs[0], detail);
    }
    if (strcmp(op, "with_u") == 0 || strcmp(op, "with_propagate") == 0) {
        return settings_measured(op, nrhs, prhs, &plhs[0], detail);
    }
    if (strcmp(op, "default") == 0) {
        mxDestroyArray(plhs[1]);
        plhs[1] = mxCreateNumericMatrix(1, (mwSize)rm_astroobs_settings_size(), mxUINT8_CLASS, mxREAL);
        return rm_astroobs_settings_default((uint8_t *)mxGetData(plhs[1]), detail);
    }
    if (strcmp(op, "with") == 0) { return with_numbers(nrhs, prhs, &plhs[0], detail); }
    mxArray *block = copy_block(prhs[1]);
    mxDestroyArray(plhs[1]);
    plhs[1] = block;
    if (nrhs >= 3) { return edit_settings(op, nrhs, prhs, plhs, detail); }
    return read_settings(op, block, &plhs[0], detail);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 2 || nlhs != 3) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "two inputs and three outputs are needed");
    }
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
    char *op = text_arg(prhs[0]);
    rm_astroobs_error_detail detail;
    memset(&detail, 0, sizeof detail);
    const int32_t status = settings_operation(op, nrhs, prhs, plhs, &detail);
    mxFree(op);
    if (status != 0) { fail(status, &detail, plhs); }
}
