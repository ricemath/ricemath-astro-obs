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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    (void)nlhs;
    if (nrhs < 2) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "an operation and a block are needed");
    }
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
    char *op = text_arg(prhs[0]);
    rm_astroobs_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status = 0;
    if (strcmp(op, "align") == 0 || strcmp(op, "key_count") == 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleScalar((double)(strcmp(op, "align") == 0
                        ? rm_astroobs_settings_align() : rm_astroobs_settings_key_count()));
        mxFree(op);
        return;
    }
    if (strcmp(op, "size") == 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleScalar((double)rm_astroobs_settings_size());
        mxFree(op);
        return;
    }
    if (strcmp(op, "info") == 0 && nrhs == 3) {
        status = settings_info(prhs[2], &plhs[0], &detail);
    } else if (strcmp(op, "with_u") == 0 || strcmp(op, "with_propagate") == 0) {
        status = settings_measured(op, nrhs, prhs, &plhs[0], &detail);
    } else if (strcmp(op, "default") == 0) {
        mxDestroyArray(plhs[1]);
        plhs[1] = mxCreateNumericMatrix(1, (mwSize)rm_astroobs_settings_size(), mxUINT8_CLASS, mxREAL);
        status = rm_astroobs_settings_default((uint8_t *)mxGetData(plhs[1]), &detail);
    } else if (strcmp(op, "with") == 0) {
        double v[5];
        const int n = nrhs - 3;
        if (nrhs < 4 || n > 5) {
            mexErrMsgIdAndTxt("ricemath:astroobs:argument", "one to five numbers are needed");
        }
        for (int k = 0; k < n; k++) {
            v[k] = number_arg(prhs[3 + k]);
        }
        char *name = text_arg(prhs[2]);
        double out = 0.0;
        status = with_call(name, (const uint8_t *)mxGetData(prhs[1]), v, n, &out, &detail);
        mxFree(name);
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleScalar(out);
    } else if (nrhs >= 3) {
        mxArray *block = copy_block(prhs[1]);
        uint8_t *p = (uint8_t *)mxGetData(block);
        char *a = text_arg(prhs[2]);
        mxDestroyArray(plhs[1]);
        plhs[1] = block;
        if (strcmp(op, "get") == 0) {
            double value = 0.0;
            status = rm_astroobs_settings_get(p, a, &value, &detail);
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateDoubleScalar(value);
        } else if (strcmp(op, "get_named") == 0) {
            char buffer[64];
            size_t length = 0;
            status = rm_astroobs_settings_get_named(p, a, buffer, sizeof buffer - 1, &length, &detail);
            buffer[length < sizeof buffer ? length : sizeof buffer - 1] = '\0';
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateString(buffer);
        } else if (strcmp(op, "set") == 0 && nrhs == 4) {
            status = rm_astroobs_settings_set(p, a, number_arg(prhs[3]), &detail);
        } else if (strcmp(op, "set_named") == 0 && nrhs == 4) {
            char *b = text_arg(prhs[3]);
            status = rm_astroobs_settings_set_named(p, a, b, &detail);
            mxFree(b);
        } else if (strcmp(op, "apply_env_var") == 0 && nrhs == 4) {
            char *b = text_arg(prhs[3]);
            int32_t applied = 0;
            status = rm_astroobs_settings_apply_env_var(p, a, b, &applied, &detail);
            mxFree(b);
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateLogicalScalar(applied != 0);
        } else if (strcmp(op, "apply_yaml") == 0 || strcmp(op, "apply_env_text") == 0) {
            size_t count = 0;
            status = (op[6] == 'y') ? rm_astroobs_settings_apply_yaml(p, a, &count, &detail)
                                    : rm_astroobs_settings_apply_env_text(p, a, &count, &detail);
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateDoubleScalar((double)count);
        } else {
            mxFree(a);
            mxFree(op);
            mexErrMsgIdAndTxt("ricemath:astroobs:argument", "unknown operation");
        }
        mxFree(a);
    } else {
        const uint8_t *p = (const uint8_t *)mxGetData(prhs[1]);
        if (strcmp(op, "yaml") == 0) {
            size_t capacity = 4096;
            size_t length = 0;
            for (;;) {
                char *buffer = (char *)mxCalloc(capacity + 1, 1);
                status = rm_astroobs_settings_write_yaml(p, buffer, capacity, &length, &detail);
                if (status == 0) {
                    buffer[length] = '\0';
                    mxDestroyArray(plhs[0]);
                    plhs[0] = mxCreateString(buffer);
                    mxFree(buffer);
                    break;
                }
                mxFree(buffer);
                if ((detail.set & RM_ASTROOBS_DETAIL_EXPECTED) == 0 || detail.expected <= capacity) {
                    break;
                }
                capacity = (size_t)detail.expected;
                memset(&detail, 0, sizeof detail);
            }
        } else if (strcmp(op, "fingerprint") == 0) {
            uint64_t value = 0;
            char text[24];
            status = rm_astroobs_settings_fingerprint(p, &value, &detail);
            (void)snprintf(text, sizeof text, "%016llx", (unsigned long long)value);
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateString(text);
        } else if (strcmp(op, "validate") == 0) {
            status = rm_astroobs_settings_validate(p, &detail);
        } else {
            mxFree(op);
            mexErrMsgIdAndTxt("ricemath:astroobs:argument", "unknown operation");
        }
    }
    mxFree(op);
    if (status != 0) {
        fail(status, &detail, plhs);
    }
}
