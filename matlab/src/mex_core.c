/* MEX gateway; generated adapters select the f64/f32 C exports. */
#include "mex.h"
#include "ricemath_astroobs.h"
#include "ricemath_astroobs_mex_table.h"
#include <stdio.h>
#include <string.h>
static void status_result(int32_t code, const rm_astroobs_error_detail *detail,
                          mxArray **plhs)
{
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *err = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(err, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(err, 0, "kind_name", mxCreateString(rm_astroobs_error_kind_name(code)));
    mxSetField(err, 0, "field", mxCreateString(detail->field));
    mxSetField(err, 0, "reason", mxCreateString(detail->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t counts[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned int k = 0; k < 5; k++) {
        if ((detail->set & (UINT32_C(1) << k)) != 0) {
            mxArray *value;
            if (k < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = counts[k];
            } else {
                value = mxCreateDoubleScalar(values[k - 3]);
            }
            const int field = mxAddField(err, numbers[k]);
            mxSetFieldByNumber(err, 0, field, value);
        }
    }
    mxDestroyArray(plhs[0]);
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    mxDestroyArray(plhs[1]);
    plhs[1] = err;
}
static double element(const mxArray *arg, size_t index)
{
    const size_t at = (mxGetNumberOfElements(arg) == 1) ? 0 : index;
    if (mxIsSingle(arg)) {
        const float *data = (const float *)mxGetData(arg);
        return (double)data[at];
    }
    const double *data = (const double *)mxGetData(arg);
    return data[at];
}
static void run_elements(const rm_mex_entry *entry, const mxArray *const *args, int single,
                         const mxArray *result, size_t total, mxArray **plhs)
{
    double wide[RM_MEX_MAX_ARGS];
    float narrow[RM_MEX_MAX_ARGS];
    const double *wide_args[RM_MEX_MAX_ARGS];
    const float *narrow_args[RM_MEX_MAX_ARGS];
    rm_astroobs_error_detail detail;
    double *out64 = (double *)mxGetData(result);
    float *out32 = (float *)mxGetData(result);
    for (size_t i = 0; i < total; i++) {
        for (size_t k = 0; k < entry->nargs; k++) {
            wide[k] = element(args[k], i);
            narrow[k] = (float)wide[k];
            wide_args[k] = &wide[k];
            narrow_args[k] = &narrow[k];
        }
        (void)memset(&detail, 0, sizeof detail);
        const int32_t code = single ? entry->call_f32(narrow_args, NULL, &out32[i], &detail)
                                    : entry->call_f64(wide_args, NULL, &out64[i], &detail);
        if (code != 0) {
            status_result(code, &detail, plhs);
            return;
        }
    }
}
static mxArray *slice_result(const mxArray *values, size_t index)
{
    mxArray *value = mxCreateNumericMatrix(1, 1, mxGetClassID(values), mxREAL);
    if (mxIsSingle(values)) {
        float *out = (float *)mxGetData(value);
        *out = ((const float *)mxGetData(values))[index];
    } else {
        double *out = (double *)mxGetData(value);
        *out = ((const double *)mxGetData(values))[index];
    }
    return value;
}
static mxArray *copy_slice(const mxArray *arg, int single)
{
    const size_t length = mxGetNumberOfElements(arg);
    mxArray *storage = mxCreateNumericMatrix((mwSize)(length ? length : 1), 1,
                                            single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    double *out64 = (double *)mxGetData(storage);
    float *out32 = (float *)mxGetData(storage);
    for (size_t i = 0; i < length; i++) {
        if (single) {
            out32[i] = (float)element(arg, i);
        } else {
            out64[i] = element(arg, i);
        }
    }
    return storage;
}
static void run_slices(const rm_mex_entry *entry, const mxArray *const *args, int single,
                       mxArray **plhs)
{
    mxArray *storage[RM_MEX_MAX_ARGS];
    const double *wide[RM_MEX_MAX_ARGS];
    const float *narrow[RM_MEX_MAX_ARGS];
    size_t lengths[RM_MEX_MAX_ARGS];
    for (size_t k = 0; k < entry->nargs; k++) {
        if (entry->slices == 2 && k >= 2 && mxGetNumberOfElements(args[k]) != 1) {
            mexErrMsgIdAndTxt("ricemath:astroobs:size", "table query and column must be scalar");
            return;
        }
        if (mxGetNumberOfDimensions(args[k]) != 2 ||
            (mxGetM(args[k]) != 1 && mxGetN(args[k]) != 1 &&
             !(mxGetM(args[k]) == 0 && mxGetN(args[k]) == 0))) {
            mexErrMsgIdAndTxt("ricemath:astroobs:size", "slice inputs must be vectors");
            return;
        }
    }
    for (size_t k = 0; k < entry->nargs; k++) {
        lengths[k] = mxGetNumberOfElements(args[k]);
        /* C requires a nonnull aligned pointer even for an empty slice. */
        storage[k] = copy_slice(args[k], single);
        wide[k] = (const double *)mxGetData(storage[k]);
        narrow[k] = (const float *)mxGetData(storage[k]);
    }
    mxArray *values = mxCreateNumericMatrix(entry->line ? 2 : 1, 1,
                                            single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    rm_astroobs_error_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = single
        ? entry->call_f32(narrow, lengths, (float *)mxGetData(values), &detail)
        : entry->call_f64(wide, lengths, (double *)mxGetData(values), &detail);
    for (size_t k = 0; k < entry->nargs; k++) {
        mxDestroyArray(storage[k]);
    }
    if (code != 0) {
        mxDestroyArray(values);
        status_result(code, &detail, plhs);
        return;
    }
    if (entry->line) {
        const char *fields[] = {"slope", "intercept"};
        mxArray *line = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetFieldByNumber(line, 0, 0, slice_result(values, 0));
        mxSetFieldByNumber(line, 0, 1, slice_result(values, 1));
        mxDestroyArray(values);
        mxDestroyArray(plhs[0]);
        plhs[0] = line;
    } else {
        mxDestroyArray(plhs[0]);
        plhs[0] = values;
    }
}
static const char *input_name(const char *names, size_t index, char *buffer, size_t size)
{
    const char *start = names;
    for (size_t k = 0; k < index && start != NULL; k++) {
        start = strchr(start, ',');
        start = (start == NULL) ? NULL : start + 1;
    }
    if (start == NULL) {
        return "unknown";
    }
    const char *end = strchr(start, ',');
    const size_t length = (end == NULL) ? strlen(start) : (size_t)(end - start);
    const size_t used = (length < size - 1) ? length : size - 1;
    (void)memcpy(buffer, start, used);
    buffer[used] = '\0';
    return buffer;
}
static int real_scalar(const mxArray *arg)
{
    return arg != NULL && !mxIsComplex(arg) && !mxIsSparse(arg) &&
           (mxIsDouble(arg) || mxIsSingle(arg)) && mxGetNumberOfElements(arg) == 1;
}
static double scalar_value(const mxArray *arg)
{
    return element(arg, 0);
}
static mxArray *measured_scalar(double value, int single)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (single) {
        *(float *)mxGetData(out) = (float)value;
    } else {
        *(double *)mxGetData(out) = value;
    }
    return out;
}
static mxArray *measured_result(const rm_mex_entry *entry, double value, double std_dev,
                                const double *gradient, int single, int unavailable,
                                const char *input)
{
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *out = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *grad = mxCreateNumericMatrix(1, (mwSize)entry->nargs,
                                          single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t k = 0; k < entry->nargs; k++) {
        const double item = unavailable ? mxGetNaN() : gradient[k];
        if (single) {
            ((float *)mxGetData(grad))[k] = (float)item;
        } else {
            ((double *)mxGetData(grad))[k] = item;
        }
    }
    mxSetField(out, 0, "value", measured_scalar(value, single));
    mxSetField(out, 0, "std_dev", measured_scalar(unavailable ? mxGetNaN() : std_dev, single));
    mxSetField(out, 0, "gradient", grad);
    if (unavailable) {
        char reason[160];
        (void)snprintf(reason, sizeof reason, "a jump at a seam near input %s; no reliable result",
                       input);
        const char *names[] = {"std_dev", "gradient"};
        mxArray *why = mxCreateStructMatrix(1, 1, 2, names);
        mxSetField(why, 0, "std_dev", mxCreateString(reason));
        mxSetField(why, 0, "gradient", mxCreateString(reason));
        mxSetField(out, 0, "unavailable", why);
    } else {
        mxSetField(out, 0, "unavailable", mxCreateStructMatrix(1, 1, 0, NULL));
    }
    return out;
}
static int parse_measured(const rm_mex_entry *entry, const mxArray *const *args, int *single,
                          double *values, double *devs)
{
    char label[64];
    for (size_t k = 0; k < entry->nargs; k++) {
        const mxArray *value = args[k];
        const mxArray *dev = NULL;
        if (mxIsStruct(args[k])) {
            if (mxGetNumberOfElements(args[k]) != 1 || mxGetNumberOfFields(args[k]) != 2 ||
                mxGetField(args[k], 0, "value") == NULL ||
                mxGetField(args[k], 0, "std_dev") == NULL) {
                mexErrMsgIdAndTxt("ricemath:astroobs:type",
                                  "input %s must be a scalar struct with fields value and std_dev",
                                  input_name(entry->names, k, label, sizeof label));
                return 0;
            }
            value = mxGetField(args[k], 0, "value");
            dev = mxGetField(args[k], 0, "std_dev");
            if (!real_scalar(dev)) {
                mexErrMsgIdAndTxt("ricemath:astroobs:type",
                                  "std_dev of input %s must be a real scalar double or single",
                                  input_name(entry->names, k, label, sizeof label));
                return 0;
            }
        }
        if (!real_scalar(value)) {
            mexErrMsgIdAndTxt("ricemath:astroobs:type",
                              "input %s must be a real scalar double or single, or a scalar struct",
                              input_name(entry->names, k, label, sizeof label));
            return 0;
        }
        *single = *single || mxIsSingle(value) || (dev != NULL && mxIsSingle(dev));
        values[k] = scalar_value(value);
        devs[k] = (dev == NULL) ? 0.0 : scalar_value(dev);
    }
    return 1;
}
static void call_measured(const rm_mex_entry *entry, const mxArray *const *args, int single,
                          mxArray **plhs)
{
    double values[RM_MEX_MAX_ARGS];
    double devs[RM_MEX_MAX_ARGS];
    char label[64];
    if (entry->prop_f64 == NULL) {
        mexErrMsgIdAndTxt("ricemath:astroobs:type", "%s does not take measured inputs", entry->name);
        return;
    }
    if (!parse_measured(entry, args, &single, values, devs)) {
        return;
    }
    double gradient[RM_MEX_MAX_ARGS];
    double out_value = 0.0;
    double out_dev = 0.0;
    int32_t note = 0;
    rm_astroobs_error_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    int32_t code;
    if (single) {
        float narrow_values[RM_MEX_MAX_ARGS];
        float narrow_devs[RM_MEX_MAX_ARGS];
        float f_value = 0.0F;
        float f_dev = 0.0F;
        for (size_t k = 0; k < entry->nargs; k++) {
            narrow_values[k] = (float)values[k];
            narrow_devs[k] = (float)devs[k];
            values[k] = (double)narrow_values[k];
            devs[k] = (double)narrow_devs[k];
        }
        code = entry->prop_f32(narrow_values, narrow_devs, &f_value, &f_dev, &note, &detail);
        out_value = (double)f_value;
        out_dev = (double)f_dev;
        if (code == 0) {
            /* The gradient comes from the double routine on inputs rounded to single. */
            rm_astroobs_error_detail spare;
            (void)memset(&spare, 0, sizeof spare);
            double ignored_value;
            double ignored_dev;
            int32_t ignored_note;
            if (entry->prop_f64(values, devs, &ignored_value, &ignored_dev, &ignored_note,
                                gradient, &spare) != 0) {
                for (size_t k = 0; k < entry->nargs; k++) {
                    gradient[k] = mxGetNaN();
                }
            }
        }
    } else {
        code = entry->prop_f64(values, devs, &out_value, &out_dev, &note, gradient, &detail);
    }
    if (code != 0) {
        status_result(code, &detail, plhs);
        return;
    }
    const int kind = (int)(note & 255);
    const size_t position = (size_t)(note >> 8);
    const char *input = input_name(entry->names, (position == 0) ? 0 : position - 1, label,
                                   sizeof label);
    mxDestroyArray(plhs[0]);
    plhs[0] = measured_result(entry, out_value, out_dev, gradient, single, kind == 2, input);
    if (kind == 1) {
        mexWarnMsgIdAndTxt("ricemath:astroobs:near_limit", "%s: near_limit: input %s", entry->name,
                           input);
    }
}
static void call_function(const rm_mex_entry *entry, int nrhs, const mxArray *const *args,
                          mxArray **plhs)
{
    if ((size_t)nrhs != entry->nargs) {
        mexErrMsgIdAndTxt("ricemath:astroobs:nargin", "%s takes %zu inputs", entry->name,
                          entry->nargs);
        return;
    }
    int single = 0;
    int measured = 0;
    for (int k = 0; k < nrhs; k++) {
        if (mxIsStruct(args[k])) {
            measured = 1;
            continue;
        }
        if (mxIsComplex(args[k]) || mxIsSparse(args[k]) ||
            !(mxIsDouble(args[k]) || mxIsSingle(args[k]))) {
            mexErrMsgIdAndTxt("ricemath:astroobs:type", "inputs must be real full double or single");
            return;
        }
        single = single || mxIsSingle(args[k]);
    }
    mxDestroyArray(plhs[0]);
    plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (measured) {
        call_measured(entry, args, single, plhs);
        return;
    }
    if (entry->slices) {
        run_slices(entry, args, single, plhs);
        return;
    }
    const mxArray *source = args[0];
    for (int k = 0; k < nrhs; k++) {
        if (mxGetNumberOfElements(args[k]) != 1) {
            source = args[k];
            break;
        }
    }
    for (int k = 0; k < nrhs; k++) {
        if (mxGetNumberOfElements(args[k]) != 1 &&
            (mxGetNumberOfDimensions(source) != mxGetNumberOfDimensions(args[k]) ||
            memcmp(mxGetDimensions(source), mxGetDimensions(args[k]),
                   (size_t)mxGetNumberOfDimensions(source) * sizeof(mwSize)) != 0)) {
            source = NULL;
            break;
        }
    }
    if (source == NULL) {
        mexErrMsgIdAndTxt("ricemath:astroobs:size", "non-scalar inputs must have the same size");
        return;
    }
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(source), mxGetDimensions(source),
                                           single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    mxDestroyArray(plhs[0]);
    plhs[0] = result;
    run_elements(entry, args, single, result, mxGetNumberOfElements(source), plhs);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt("ricemath:astroobs:nargin", "the first argument is a function name");
        return;
    }
    if (nlhs > 2) {
        mexErrMsgIdAndTxt("ricemath:astroobs:nargout", "at most two outputs");
        return;
    }
    mxArray *outputs[2] = {mxCreateDoubleMatrix(0, 0, mxREAL),
                           mxCreateDoubleMatrix(0, 0, mxREAL)};
    char *name = mxArrayToString(prhs[0]);
    if (strcmp(name, "version") == 0) {
        mxDestroyArray(outputs[0]);
        outputs[0] = mxCreateString(rm_astroobs_version());
    } else if (strcmp(name, "functions") == 0) {
        mxArray *cells = mxCreateCellMatrix((mwSize)rm_mex_count, 1);
        for (size_t i = 0; i < rm_mex_count; i++) {
            mxSetCell(cells, (mwIndex)i, mxCreateString(rm_mex_table[i].name));
        }
        mxDestroyArray(outputs[0]);
        outputs[0] = cells;
    } else {
        const rm_mex_entry *entry = NULL;
        for (size_t i = 0; i < rm_mex_count; i++) {
            if (strcmp(rm_mex_table[i].name, name) == 0) {
                entry = &rm_mex_table[i];
                break;
            }
        }
        if (entry == NULL) {
            mexErrMsgIdAndTxt("ricemath:astroobs:unknown", "unknown function: %s", name);
        } else {
            call_function(entry, nrhs - 1, &prhs[1], outputs);
        }
    }
    mxFree(name);
    plhs[0] = outputs[0];
    if (nlhs == 2) {
        plhs[1] = outputs[1];
    } else {
        mxDestroyArray(outputs[1]);
    }
}
