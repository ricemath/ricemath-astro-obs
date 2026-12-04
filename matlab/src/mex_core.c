/* MEX gateway over the C library: one translation unit, dispatch by name.
 * Call: ricemath_astroobs_mex('<name>', x1, ..., xn), or the commands 'version' and 'functions'.
 * Inputs are real double or single arrays (a scalar is broadcast); any single input selects the
 * _f32 export. A C status throws ricemath:astroobs:<kind name> with the detail text.
 * Functions with slice, buffer or struct results are bound by a later part.
 */
#include "mex.h"
#include "ricemath_astroobs.h"
#include "ricemath_astroobs_mex_table.h"
#include <stdio.h>
#include <string.h>

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < rm_mex_count; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static void raise_status(int32_t code, const rm_astroobs_error_detail *detail)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:astroobs:%s", rm_astroobs_error_kind_name(code));
    if (detail->field[0] != '\0') {
        mexErrMsgIdAndTxt(id, "%s: %s", detail->field, detail->reason);
    } else {
        mexErrMsgIdAndTxt(id, "%s", detail->reason);
    }
}

static int check_inputs(int count, const mxArray *const *args)
{
    for (int k = 0; k < count; k++) {
        const mxArray *arg = args[k];
        if (!mxIsNumeric(arg) || mxIsComplex(arg) || !(mxIsDouble(arg) || mxIsSingle(arg))) {
            return 1;
        }
    }
    return 0;
}

static int same_dims(const mxArray *left, const mxArray *right)
{
    const mwSize rank = mxGetNumberOfDimensions(left);
    if (rank != mxGetNumberOfDimensions(right)) {
        return 0;
    }
    const mwSize *dl = mxGetDimensions(left);
    const mwSize *dr = mxGetDimensions(right);
    for (mwSize d = 0; d < rank; d++) {
        if (dl[d] != dr[d]) {
            return 0;
        }
    }
    return 1;
}

/* Returns the argument that sets the output shape (the first non-scalar), or null on a mismatch. */
static const mxArray *shape_source(int count, const mxArray *const *args)
{
    const mxArray *source = args[0];
    for (int k = 0; k < count; k++) {
        if (mxGetNumberOfElements(args[k]) != 1) {
            source = args[k];
            break;
        }
    }
    for (int k = 0; k < count; k++) {
        if (mxGetNumberOfElements(args[k]) != 1 && !same_dims(source, args[k])) {
            return NULL;
        }
    }
    return source;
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
    rm_astroobs_error_detail detail;
    double *out64 = (double *)mxGetData(result);
    float *out32 = (float *)mxGetData(result);
    for (size_t i = 0; i < total; i++) {
        for (size_t k = 0; k < entry->nargs; k++) {
            wide[k] = element(args[k], i);
            narrow[k] = (float)wide[k];
        }
        (void)memset(&detail, 0, sizeof detail);
        const int32_t code = single ? entry->call_f32(narrow, &out32[i], &detail)
                                    : entry->call_f64(wide, &out64[i], &detail);
        if (code != 0) {
            raise_status(code, &detail);
            return;
        }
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
    if (check_inputs(nrhs, args) != 0) {
        mexErrMsgIdAndTxt("ricemath:astroobs:type", "inputs must be real double or single");
        return;
    }
    const mxArray *source = shape_source(nrhs, args);
    if (source == NULL) {
        mexErrMsgIdAndTxt("ricemath:astroobs:size", "non-scalar inputs must have the same size");
        return;
    }
    int single = 0;
    for (int k = 0; k < nrhs; k++) {
        single = single || mxIsSingle(args[k]);
    }
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(source), mxGetDimensions(source),
                                           single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    run_elements(entry, args, single, result, mxGetNumberOfElements(source));
    plhs[0] = result;
}

static void list_functions(mxArray **plhs)
{
    mxArray *cells = mxCreateCellMatrix((mwSize)rm_mex_count, 1);
    for (size_t i = 0; i < rm_mex_count; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_mex_table[i].name));
    }
    plhs[0] = cells;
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
        list_functions(plhs);
    } else {
        const rm_mex_entry *entry = find_entry(name);
        if (entry == NULL) {
            mexErrMsgIdAndTxt("ricemath:astroobs:unknown", "unknown function: %s", name);
        } else {
            call_function(entry, nrhs - 1, &prhs[1], plhs);
        }
    }
    mxFree(name);
}
