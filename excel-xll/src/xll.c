#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_astroobs.h"
#include "ricemath_astroobs_settings.h"
#include "ricemath_astro_obs_uncertain.h"
#include <stdio.h>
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
#define PARAM_S2 PARAM_2
#define PARAM_S3 PARAM_3
#define PARAM_S4 PARAM_4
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
/* A selector (curve, set or convention) arrives as a number and must be a whole number in range. */
static int selector(double x, int32_t *id) {
    if (!(x >= -2147483648.0 && x <= 2147483647.0) || x != (double)(int32_t)x) { return 0; }
    *id = (int32_t)x; return 1;
}
#define CALL_S2 id, b
#define CALL_S3 id, b, c
#define CALL_S4 id, b, c, d
#define BODY_SEL(fn, shape) \
    int32_t id = 0; double value = 0; \
    if (!selector(a, &id)) { return finish(RM_ASTROOBS_INVALID_INPUT, 0); } \
    int32_t status = rm_astroobs_##fn(CALL_##shape, &value, NULL); return finish(status, value);
#define BODY_S2(fn) BODY_SEL(fn, S2)
#define BODY_S3(fn) BODY_SEL(fn, S3)
#define BODY_S4(fn) BODY_SEL(fn, S4)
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

/* _U functions: n values then n standard deviations in; one row (value, std_dev, note) out. */
#define PU_1 double a, double sa
#define PU_2 double a, double b, double sa, double sb
#define PU_3 double a, double b, double c, double sa, double sb, double sc
#define PU_4 double a, double b, double c, double d, double sa, double sb, double sc, double sd
#define PU_5 double a, double b, double c, double d, double e, double sa, double sb, double sc, double sd, double se
#define PU_6 double a, double b, double c, double d, double e, double f, double sa, double sb, double sc, double sd, double se, double sf
#define PU_8 double a, double b, double c, double d, double e, double f, double g, double h, double sa, double sb, double sc, double sd, double se, double sf, double sg, double sh
#define MU_1 mk(a, sa)
#define MU_2 MU_1, mk(b, sb)
#define MU_3 MU_2, mk(c, sc)
#define MU_4 MU_3, mk(d, sd)
#define MU_5 MU_4, mk(e, se)
#define MU_6 MU_5, mk(f, sf)
#define MU_8 MU_6, mk(g, sg), mk(h, sh)
static rm_measured mk(double value, double std_dev) {
    rm_measured m; m.value = value; m.std_dev = std_dev; return m;
}
/* Text of a note cell: ASCII, at most 255 characters, counted first as Excel wants it. */
static void note_text(XCHAR *buffer, const char *ascii) {
    size_t length = strlen(ascii);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)length;
}
static XLOPER12 *finish_u(int32_t status, const rm_measured_out *out, const rm_astroobs_error_detail *detail) {
    static _Thread_local XLOPER12 cells[3];
    static _Thread_local XCHAR note[256];
    int32_t kind = out->note & 255;
    int refused = status != 0;
    int unavailable = !refused && kind == RM_ASTRO_OBS_NOTE_UNAVAILABLE;
    cells[2].xltype = xltypeStr; cells[2].val.str = note;
    if (refused || unavailable) {
        int32_t code = rm_astroobs_error_kind(status);
        int number = refused && (code == RM_ASTROOBS_INVALID_INPUT || code == RM_ASTROOBS_NO_VALUE);
        cells[0].xltype = xltypeErr; cells[1].xltype = xltypeErr;
        cells[0].val.err = number ? xlerrNum : xlerrValue;
        if (unavailable) { cells[0].val.err = xlerrNA; }
        cells[1].val.err = cells[0].val.err;
        note_text(note, detail->reason[0] != '\0' ? detail->reason : "unavailable");
    } else {
        char text[96] = {0};
        cells[0].xltype = xltypeNum; cells[0].val.num = out->value;
        cells[1].xltype = xltypeNum; cells[1].val.num = out->std_dev;
        if (kind == RM_ASTRO_OBS_NOTE_NEAR_LIMIT) {
            int32_t position = out->note / 256;
            (void)snprintf(text, sizeof text,
                           "near_limit: the 2 standard deviation interval of input %d leaves its range",
                           (int)position);
        }
        note_text(note, text);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define UDFU(fn, id, shape, help, args) \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn##_u(PU_##shape); \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn##_u(PU_##shape) { \
        rm_measured_out out = {0, 0, 0}; rm_astroobs_error_detail detail; memset(&detail, 0, sizeof detail); \
        int32_t status = rm_astroobs_##fn##_u(MU_##shape, &out, &detail); \
        return finish_u(status, &out, &detail); \
    }
#include "udf_u_list.h"
#undef UDFU

static void text(XLOPER12 *operand, XCHAR buffer[256], const char *ascii) {
    uint64_t length = strlen(ascii);
    if (length > 255) { length = 255; }
    for (uint64_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)length; operand->val.str = buffer; operand->xltype = xltypeStr;
}
/* Metadata needs no settings handle and owns only per-thread return cells. */
XLL_EXPORT XLOPER12 *__stdcall xll_version(void);
XLL_EXPORT XLOPER12 *__stdcall xll_version(void) {
    static _Thread_local XCHAR buffer[256];
    text(&result, buffer, rm_astroobs_version());
    return &result;
}
XLL_EXPORT XLOPER12 *__stdcall xll_settings_align(void);
XLL_EXPORT XLOPER12 *__stdcall xll_settings_align(void) {
    return finish(0, (double)rm_astroobs_settings_align());
}
XLL_EXPORT XLOPER12 *__stdcall xll_settings_key_count(void);
XLL_EXPORT XLOPER12 *__stdcall xll_settings_key_count(void) {
    return finish(0, (double)rm_astroobs_settings_key_count());
}
XLL_EXPORT XLOPER12 *__stdcall xll_settings_info(double index);
XLL_EXPORT XLOPER12 *__stdcall xll_settings_info(double index) {
    int32_t id = 0;
    if (!selector(index, &id) || id < 0) { return finish(RM_ASTROOBS_INVALID_INPUT, 0); }
    rm_astroobs_key_info info = {0};
    int32_t status = rm_astroobs_settings_info((size_t)id, &info, NULL);
    if (status != 0) { return finish(status, 0); }
    static _Thread_local XLOPER12 cells[10];
    static _Thread_local XCHAR buffers[6][256];
    const double numbers[] = {(double)info.kind, info.default_value, info.min, info.max};
    const char *const strings[] = {info.key, info.default_name, info.unit, info.citation, info.locator, info.text};
    for (size_t i = 0; i < 4; ++i) {
        cells[i].xltype = xltypeNum;
        cells[i].val.num = numbers[i];
    }
    for (size_t i = 0; i < 6; ++i) { text(&cells[i + 4], buffers[i], strings[i]); }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells;
    result.val.array.rows = 1;
    result.val.array.columns = 10;
    return &result;
}

static int register_udf(XLOPER12 *module, const char *procedure, const char *type,
                        const char *name, const char *help, const char *arguments, int arity) {
    XLOPER12 values[40] = {0}; XLOPER12 *args[40]; XCHAR strings[39][256] = {{0}};
    const char *fields[] = {procedure, type, name, arguments, "", "ricemath astroobs", "", "", help, help, help, help};
    args[0] = module;
    for (uint64_t i = 0; i < 39; ++i) {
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
#define TYPE_0 "Q$"
#define TYPE_1 "QB$"
#define TYPE_2 "QBB$"
#define TYPE_3 "QBBB$"
#define TYPE_4 "QBBBB$"
#define TYPE_5 "QBBBBB$"
#define TYPE_6 "QBBBBBB$"
#define TYPE_8 "QBBBBBBBB$"
#define TYPE_S2 TYPE_2
#define TYPE_S3 TYPE_3
#define TYPE_S4 TYPE_4
#define TYPE_U1 "QBB$"
#define TYPE_U2 "QBBBB$"
#define TYPE_U3 "QBBBBBB$"
#define TYPE_U4 "QBBBBBBBB$"
#define TYPE_U5 "QBBBBBBBBBB$"
#define TYPE_U6 "QBBBBBBBBBBBB$"
#define TYPE_U8 "QBBBBBBBBBBBBBBBB$"
#define TYPE_L "QQQ$"
#define TYPE_T "QQ$"
#define TYPE_I "QQQB$"
#define TYPE_D "QQQBB$"
    static const struct { const char *procedure, *type, *name, *help, *arguments; } rows[] = {
#define UDF(fn, id, shape, help, args) {"xll_" #fn, TYPE_##shape, "ASTROOBS." #id, help, args},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help, args) {"xll_" #fn "_u", TYPE_U##shape, "ASTROOBS." #id, help, args},
#include "udf_u_list.h"
#undef UDFU
#define UDFM(fn, id, shape, help, args) {"xll_" #fn, TYPE_##shape, "ASTROOBS." #id, help, args},
#include "udf_meta_list.h"
#undef UDFM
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
