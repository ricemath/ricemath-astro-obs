#include <stdint.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_astroobs.h"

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
#define CALL_1 a
#define CALL_2 a, b
#define CALL_3 a, b, c
#define UDF(fn, id, shape, help, args) \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn(PARAM_##shape); \
    XLL_EXPORT XLOPER12 *__stdcall xll_##fn(PARAM_##shape) { \
        double value = 0; int32_t status = rm_astroobs_##fn(CALL_##shape, &value, NULL); \
        return finish(status, value); \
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
    XLOPER12 values[13] = {0}; XLOPER12 *args[13]; XCHAR strings[12][256] = {{0}};
    const char *fields[] = {procedure, type, name, arguments, "", "ricemath astroobs", "", "", help, help, help, help};
    args[0] = module;
    for (uint64_t i = 0; i < 12; ++i) {
        XLOPER12 *operand = &values[i + 1];
        if (i == 4) { operand->xltype = xltypeNum; operand->val.num = 1; }
        else { text(operand, strings[i], fields[i]); }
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
#define UDF(fn, id, shape, help, args) \
    if (!register_udf(&module, "xll_" #fn, TYPE_##shape, "ASTROOBS." #id, help, args, shape)) { success = 0; }
#include "udf_list.h"
#undef UDF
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
