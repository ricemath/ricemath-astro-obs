#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_astroobs.h"
#include <stddef.h>

static XllCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t status, double value) {
    int32_t kind = rm_astroobs_error_kind(status);
    result.xltype = status == 0 ? xltypeNum : xltypeErr;
    if (status == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_ASTROOBS_INVALID_INPUT || kind == RM_ASTROOBS_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define PARAM_1 double a
#define PARAM_2 double a, double b
#define PARAM_3 double a, double b, double c
#define PARAM_4 PARAM_3, double d
#define PARAM_5 PARAM_4, double e
#define PARAM_6 PARAM_5, double f
#define PARAM_8 PARAM_6, double g, double h
#define PARAM_L XLOPER12 *a, XLOPER12 *b
#define PARAM_T XLOPER12 *a
#define PARAM_I XLOPER12 *a, XLOPER12 *b, double c
#define PARAM_D PARAM_I, double d
#define CALL_1 a
#define CALL_2 a, b
#define CALL_3 a, b, c
#define CALL_4 CALL_3, d
#define CALL_5 CALL_4, e
#define CALL_6 CALL_5, f
#define CALL_8 CALL_6, g, h
/* xlCoerce owns its temporary operand; this copy is owned only for this call. */
static int slice(XLOPER12 *input, double **data, size_t *length) {
    if (input == NULL || callback == NULL) { return 0; }
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.integer = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int valid = coerced.xltype == xltypeMulti && coerced.val.array.rows >= 0 && coerced.val.array.columns >= 0;
    if (valid) {
        *length = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        valid = *length <= SIZE_MAX / sizeof(double) && (*length == 0 || coerced.val.array.lparray != NULL);
    }
    if (valid) {
        *data = malloc((*length == 0 ? 1 : *length) * sizeof(double)); valid = *data != NULL;
    }
    if (valid) {
        for (size_t i = 0; i < *length; ++i) {
            const XLOPER12 *cell = &coerced.val.array.lparray[i];
            if (cell->xltype == xltypeNum) { (*data)[i] = cell->val.num; }
            else if (cell->xltype == xltypeInt) { (*data)[i] = cell->val.integer; }
            else { valid = 0; break; }
        }
    }
    XLOPER12 *free_args[] = {&coerced};
    if (callback(xlFree, 1, free_args, NULL) != xlretSuccess) { valid = 0; }
    return valid;
}
#define BODY_SCALAR(fn, shape) \
    double value = 0; int32_t status = rm_astroobs_##fn(CALL_##shape, &value, NULL); return finish(status, value);
#define BODY_1(fn) BODY_SCALAR(fn, 1)
#define BODY_2(fn) BODY_SCALAR(fn, 2)
#define BODY_3(fn) BODY_SCALAR(fn, 3)
#define BODY_4(fn) BODY_SCALAR(fn, 4)
#define BODY_5(fn) BODY_SCALAR(fn, 5)
#define BODY_6(fn) BODY_SCALAR(fn, 6)
#define BODY_8(fn) BODY_SCALAR(fn, 8)
#define BODY_T(fn) \
    double *data = NULL; size_t length = 0; double value = 0; int32_t status = RM_ASTROOBS_UNKNOWN_ERROR; \
    if (slice(a, &data, &length)) { status = rm_astroobs_##fn(data, length, &value, NULL); } \
    free(data); return finish(status, value);
#define BODY_L(fn) \
    double *x = NULL; double *y = NULL; size_t nx = 0; size_t ny = 0; \
    rm_astroobs_line_fit fit = {0}; int32_t status = RM_ASTROOBS_UNKNOWN_ERROR; \
    if (slice(a, &x, &nx) && slice(b, &y, &ny)) { status = rm_astroobs_##fn(x, nx, y, ny, &fit, NULL); } \
    free(x); free(y); \
    if (status != 0) { return finish(status, 0); } \
    static _Thread_local XLOPER12 cells[2]; cells[0].xltype = xltypeNum; cells[0].val.num = fit.slope; \
    cells[1].xltype = xltypeNum; cells[1].val.num = fit.intercept; \
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 2; return &result;
#define TABLE_I c
#define TABLE_D c, d
#define BODY_TABLE(fn, shape) \
    double *x = NULL; double *y = NULL; size_t nx = 0; size_t ny = 0; \
    double value = 0; int32_t status = RM_ASTROOBS_UNKNOWN_ERROR; \
    if (slice(a, &x, &nx) && slice(b, &y, &ny)) { status = rm_astroobs_##fn(x, nx, y, ny, TABLE_##shape, &value, NULL); } \
    free(x); free(y); return finish(status, value);
#define BODY_I(fn) BODY_TABLE(fn, I)
#define BODY_D(fn) BODY_TABLE(fn, D)
#define UDF(fn, id, shape, help, args) \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn(PARAM_##shape); \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn(PARAM_##shape) { \
        BODY_##shape(fn) \
    }
#include "udf_list.h"
#undef UDF

static void text(XLOPER12 *operand, XCHAR buffer[256], const char *ascii) {
    uint64_t length = strlen(ascii);
    if (length > 255) { length = 255; }
    for (uint64_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)length; operand->val.str = buffer; operand->xltype = xltypeStr;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *type,
                        const char *name, const char *help, const char *arguments, int arity) {
    XLOPER12 values[18] = {0}; XLOPER12 *args[18]; XCHAR strings[17][256] = {{0}};
    const char *fields[] = {procedure, type, name, arguments, "", "ricemath astroobs", "", "", help, help, help, help};
    args[0] = module;
    for (uint64_t i = 0; i < 17; ++i) {
        XLOPER12 *operand = &values[i + 1];
        if (i == 4) { operand->xltype = xltypeNum; operand->val.num = 1; }
        else { text(operand, strings[i], i < 12 ? fields[i] : help); }
        args[i + 1] = operand;
    }
    XLOPER12 registered = {0};
    int status = callback(xlfRegister, 10 + arity, args, &registered);
    return status == xlretSuccess && registered.xltype == xltypeNum;
}
XLL_EXPORT int __stdcall xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC address = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
    if (address == NULL) { return 0; }
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int success = 1;
#define TYPE_1 "QB$"
#define TYPE_2 "QBB$"
#define TYPE_3 "QBBB$"
#define TYPE_4 "QBBBB$"
#define TYPE_5 "QBBBBB$"
#define TYPE_6 "QBBBBBB$"
#define TYPE_8 "QBBBBBBBB$"
#define TYPE_L "QQQ$"
#define TYPE_T "QQ$"
#define TYPE_I "QQQB$"
#define TYPE_D "QQQBB$"
    static const struct { const char *procedure, *type, *name, *help, *arguments; } rows[] = {
#define UDF(fn, id, shape, help, args) {"xll_" #fn, TYPE_##shape, "ASTROOBS." #id, help, args},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(rows) / sizeof(*rows); ++i) {
        if (!register_udf(&module, rows[i].procedure, rows[i].type, rows[i].name, rows[i].help,
                          rows[i].arguments, (int)strlen(rows[i].type) - 2)) { success = 0; }
    }
    XLOPER12 *free_args[] = {&module};
    if (callback(xlFree, 1, free_args, NULL) != xlretSuccess) { success = 0; }
    return success;
}
XLL_EXPORT int __stdcall xlAutoClose(void) { return 1; }
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && ((action->xltype == xltypeInt && action->val.integer == 1) ||
        (action->xltype == xltypeNum && action->val.num == 1))) {
        text(&result, name, "ricemath astroobs"); return &result;
    }
    return finish(RM_ASTROOBS_UNKNOWN_ERROR, 0);
}
