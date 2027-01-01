/* Settings metadata and measured forms for the settings gateway. */
#include "ricemath_astro_obs_uncertain.h"
#include <math.h>

static int32_t settings_info(const mxArray *index, mxArray **result,
                             rm_astroobs_error_detail *detail)
{
    const double value = number_arg(index);
    const size_t count = rm_astroobs_settings_key_count();
    if (!isfinite(value) || value < 0.0 || floor(value) != value || value > (double)count) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "index must be a nonnegative integer in range");
    }
    rm_astroobs_key_info info;
    const int32_t status = rm_astroobs_settings_info((size_t)value, &info, detail);
    if (status != 0) { return status; }
    const char *fields[] = {"kind", "default_value", "min", "max", "key", "default_name",
                            "unit", "citation", "locator", "text"};
    mxArray *out = mxCreateStructMatrix(1, 1, 10, fields);
    mxSetField(out, 0, "kind", mxCreateDoubleScalar((double)info.kind));
    mxSetField(out, 0, "default_value", mxCreateDoubleScalar(info.default_value));
    mxSetField(out, 0, "min", mxCreateDoubleScalar(info.min));
    mxSetField(out, 0, "max", mxCreateDoubleScalar(info.max));
    mxSetField(out, 0, "key", mxCreateString(info.key));
    mxSetField(out, 0, "default_name", mxCreateString(info.default_name));
    mxSetField(out, 0, "unit", mxCreateString(info.unit));
    mxSetField(out, 0, "citation", mxCreateString(info.citation));
    mxSetField(out, 0, "locator", mxCreateString(info.locator));
    mxSetField(out, 0, "text", mxCreateString(info.text));
    mxDestroyArray(*result);
    *result = out;
    return 0;
}

static rm_measured measured_arg(const mxArray *arg)
{
    rm_measured value = {0.0, 0.0};
    if (!mxIsStruct(arg)) {
        value.value = number_arg(arg);
        return value;
    }
    const mxArray *v = mxGetField(arg, 0, "value");
    const mxArray *s = mxGetField(arg, 0, "std_dev");
    if (mxGetNumberOfElements(arg) != 1 || v == NULL || s == NULL) {
        mexErrMsgIdAndTxt("ricemath:astroobs:type", "a scalar struct with value and std_dev is needed");
    }
    value.value = number_arg(v);
    value.std_dev = number_arg(s);
    return value;
}

static mxArray *settings_measured_result(rm_measured_out value, double gradient, int propagated)
{
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *out = mxCreateStructMatrix(1, 1, propagated ? 4 : 2, fields);
    mxSetField(out, 0, "value", mxCreateDoubleScalar(value.value));
    mxSetField(out, 0, "std_dev", mxCreateDoubleScalar(value.std_dev));
    if (propagated) {
        mxSetField(out, 0, "gradient", mxCreateDoubleScalar(gradient));
        mxSetField(out, 0, "unavailable", mxCreateStructMatrix(1, 1, 0, NULL));
    }
    if (value.note != 0) {
        mexWarnMsgIdAndTxt("ricemath:astroobs:near_limit", "%s",
                          rm_astro_obs_note_text(value.note));
    }
    return out;
}

static int32_t settings_measured(const char *op, int nrhs, const mxArray *prhs[],
                                 mxArray **result, rm_astroobs_error_detail *detail)
{
    if (nrhs < 4) {
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "a function and a measured input are needed");
    }
    mxArray *block = copy_block(prhs[1]);
    const uint8_t *settings = (const uint8_t *)mxGetData(block);
    char *name = text_arg(prhs[2]);
    const int dust = strcmp(name, "dust_extinction_magnitude") == 0;
    const int stellar = strcmp(name, "stellar_colour_excess") == 0;
    mxFree(name);
    if ((!dust && !stellar) || nrhs != (dust ? 5 : 4)) {
        mxDestroyArray(block);
        mexErrMsgIdAndTxt("ricemath:astroobs:argument", "unsupported measured settings call");
    }
    const double wavelength = dust ? number_arg(prhs[3]) : 0.0;
    const rm_measured input = measured_arg(prhs[nrhs - 1]);
    rm_measured_out out = {0.0, 0.0, 0};
    double gradient = 0.0;
    const int propagated = strcmp(op, "with_propagate") == 0;
    int32_t status;
    if (propagated) {
        /* One measured input has only the identity correlation matrix. */
        status = dust ? rm_astroobs_dust_extinction_magnitude_with_propagate(settings, wavelength,
                           &input.value, &input.std_dev, NULL, &out.value, &out.std_dev,
                           &out.note, &gradient, detail)
                      : rm_astroobs_stellar_colour_excess_with_propagate(settings,
                           &input.value, &input.std_dev, NULL, &out.value, &out.std_dev,
                           &out.note, &gradient, detail);
    } else {
        status = dust ? rm_astroobs_dust_extinction_magnitude_with_u(settings, wavelength,
                                                                   input, &out, detail)
                      : rm_astroobs_stellar_colour_excess_with_u(settings, input, &out, detail);
    }
    mxDestroyArray(block);
    if (status == 0) {
        mxDestroyArray(*result);
        *result = settings_measured_result(out, gradient, propagated);
    }
    return status;
}
