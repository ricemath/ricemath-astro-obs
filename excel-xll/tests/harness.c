#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <winnt.h>
#include "xll_abi.h"
#include "ricemath_astroobs.h" // IWYU pragma: keep

static unsigned registrations[53];
static unsigned failures;
static unsigned frees;
static int reject_registration;
static const char *const names[] = {
#define UDF(fn, id, shape, help, args) "ASTROOBS." #id,
#include "udf_list.h"
#undef UDF
};
#define RT_1 "QB$"
#define RT_2 "QBB$"
#define RT_3 "QBBB$"
#define RT_4 "QBBBB$"
#define RT_5 "QBBBBB$"
#define RT_6 "QBBBBBB$"
#define RT_8 "QBBBBBBBB$"
#define RT_L "QQQ$"
#define RT_T "QQ$"
static const char *const types[] = {
#define UDF(fn, id, shape, help, args) RT_##shape,
#include "udf_list.h"
#undef UDF
};
static const char *const procedures[] = {
#define UDF(fn, id, shape, help, args) "xll_" #fn,
#include "udf_list.h"
#undef UDF
};
static void check(int condition, const char *message) {
    if (!condition) { ++failures; fprintf(stderr, "FAIL: %s\n", message); }
}
static int text_equal(const XLOPER12 *value, const char *text) {
    uint64_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        length != value->val.str[0]) { return 0; }
    for (uint64_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
XLL_EXPORT int __stdcall MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
XLL_EXPORT int __stdcall MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {11, 'h','a','r','n','e','s','s','.','x','l','l'};
    if (function == xlGetName && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count < 11 || args == NULL || result == NULL) { return 1; }
    for (uint64_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        if (text_equal(args[3], names[i])) {
            ++registrations[i];
            check(text_equal(args[2], types[i]), "thread-safe registration type");
            check(count == 8 + (int)strlen(types[i]), "registration argument count");
            check(text_equal(args[1], procedures[i]), "registered procedure");
            check(text_equal(args[6], "ricemath astroobs"), "category");
            check(args[9]->xltype == xltypeStr && args[9]->val.str[0] != 0, "function help");
            result->xltype = reject_registration ? xltypeErr : xltypeNum;
            result->val.num = 1; return xlretSuccess;
        }
    }
    check(0, "unexpected registration"); return 1;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    check(address != NULL, name); return address;
}
static uint64_t bits(double value) {
    uint64_t word = 0; memcpy(&word, &value, sizeof(word)); return word;
}
#define TEST_1(fn, a, b, c, invalid) static void test_##fn(HMODULE module) { \
    typedef XLOPER12 *(__stdcall *Function)(double); Function call = NULL; \
    FARPROC address = symbol(module, "xll_" #fn); memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_astroobs_##fn(a, &expected, NULL) == 0, "C success"); \
        const XLOPER12 *value = call(a); \
        check(value->xltype == xltypeNum && bits(value->val.num) == bits(expected), #fn " bits"); \
        value = call(invalid); check(value->xltype == xltypeErr && value->val.err == xlerrNum, #fn " invalid"); } \
}
#define TEST_2(fn, a, b, c, invalid) static void test_##fn(HMODULE module) { \
    typedef XLOPER12 *(__stdcall *Function)(double, double); Function call = NULL; \
    FARPROC address = symbol(module, "xll_" #fn); memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_astroobs_##fn(a, b, &expected, NULL) == 0, "C success"); \
        const XLOPER12 *value = call(a, b); \
        check(value->xltype == xltypeNum && bits(value->val.num) == bits(expected), #fn " bits"); \
        value = call(a, invalid); check(value->xltype == xltypeErr && value->val.err == xlerrNum, #fn " invalid"); } \
}
#define TEST_3(fn, a, b, c, invalid) static void test_##fn(HMODULE module) { \
    typedef XLOPER12 *(__stdcall *Function)(double, double, double); Function call = NULL; \
    FARPROC address = symbol(module, "xll_" #fn); memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_astroobs_##fn(a, b, c, &expected, NULL) == 0, "C success"); \
        const XLOPER12 *value = call(a, b, c); \
        check(value->xltype == xltypeNum && bits(value->val.num) == bits(expected), #fn " bits"); \
        value = call(a, b, invalid); check(value->xltype == xltypeErr && value->val.err == xlerrNum, #fn " invalid"); } \
}
TEST_1(airmass_plane_parallel, 0.5, 0, 0, -1)
TEST_2(airmass_spherical, 0.5, 758, 0, 0)
TEST_2(airmass_exponential, 0.5, 758, 0, 0)
TEST_3(observed_magnitude, 10, 0.15, 2, -1)
static void test_manager(HMODULE module) {
    typedef XLOPER12 *(__stdcall *Manager)(const XLOPER12 *);
    Manager manager = NULL;
    FARPROC address = symbol(module, "xlAddInManagerInfo12");
    memcpy((void *)&manager, (const void *)&address, sizeof(manager));
    if (manager == NULL) { return; }
    XLOPER12 action = {0}; action.xltype = xltypeInt; action.val.integer = 1;
    check(text_equal(manager(&action), "ricemath astroobs"), "manager name");
    const XLOPER12 *error = manager(NULL);
    check(error->xltype == xltypeErr && error->val.err == xlerrValue, "manager invalid action");
}
#include "replay.c"
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 1; }
    typedef int (__stdcall *Lifecycle)(void);
    Lifecycle open = NULL; Lifecycle close = NULL;
    FARPROC lifecycle_address = symbol(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&lifecycle_address, sizeof(open));
    lifecycle_address = symbol(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&lifecycle_address, sizeof(close));
    if (open != NULL && close != NULL) {
        check(open() == 1, "xlAutoOpen");
        for (uint64_t i = 0; i < sizeof(registrations) / sizeof(*registrations); ++i) { check(registrations[i] == 1, "registered once"); }
        check(frees == 1, "module name freed");
        test_airmass_plane_parallel(module);
        test_airmass_spherical(module);
        test_airmass_exponential(module);
        test_observed_magnitude(module);
        test_manager(module);
        coverage(); replay(module, argv[2]);
        reject_registration = 1; check(open() == 0, "registration error rejected");
        check(close() == 1, "xlAutoClose");
    }
    check(FreeLibrary(module) != 0, "FreeLibrary");
    printf("XLL: 53 registrations, C-bit checks for every UDF, 4 invalid inputs; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
