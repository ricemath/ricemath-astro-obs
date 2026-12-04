/* MEX gateway; generated adapters select the f64/f32 C exports. */
#include "mex.h"
#include "ricemath_astroobs.h"
#include "ricemath_astroobs_mex_table.h"
#include <stdio.h>
#include <string.h>
static void raise_status(int32_t code, const rm_astroobs_error_detail *detail)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:astroobs:%s", rm_astroobs_error_kind_name(code));
    mexErrMsgIdAndTxt(id, "%s%s%s", detail->field,
                      detail->field[0] != '\0' ? ": " : "", detail->reason);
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
                         const mxArray *result, size_t total)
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
            raise_status(code, &detail);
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
        raise_status(code, &detail);
        return;
    }
    if (entry->line) {
        const char *fields[] = {"slope", "intercept"};
        mxArray *line = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetFieldByNumber(line, 0, 0, slice_result(values, 0));
        mxSetFieldByNumber(line, 0, 1, slice_result(values, 1));
        mxDestroyArray(values);
        plhs[0] = line;
    } else {
        plhs[0] = values;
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
    for (int k = 0; k < nrhs; k++) {
        if (mxIsComplex(args[k]) || mxIsSparse(args[k]) ||
            !(mxIsDouble(args[k]) || mxIsSingle(args[k]))) {
            mexErrMsgIdAndTxt("ricemath:astroobs:type", "inputs must be real full double or single");
            return;
        }
        single = single || mxIsSingle(args[k]);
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
    run_elements(entry, args, single, result, mxGetNumberOfElements(source));
    plhs[0] = result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt("ricemath:astroobs:nargin", "the first argument is a function name");
        return;
    }
    if (nlhs > 1) {
        mexErrMsgIdAndTxt("ricemath:astroobs:nargout", "at most one output");
        return;
    }
    char *name = mxArrayToString(prhs[0]);
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_astroobs_version());
    } else if (strcmp(name, "functions") == 0) {
        mxArray *cells = mxCreateCellMatrix((mwSize)rm_mex_count, 1);
        for (size_t i = 0; i < rm_mex_count; i++) {
            mxSetCell(cells, (mwIndex)i, mxCreateString(rm_mex_table[i].name));
        }
        plhs[0] = cells;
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
            call_function(entry, nrhs - 1, &prhs[1], plhs);
        }
    }
    mxFree(name);
}
