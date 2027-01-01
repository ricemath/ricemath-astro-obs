#include <stdint.h>
#include <stddef.h>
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


static unsigned failures;
static unsigned frees;
static int reject_registration;
static int reject_coercion;
static const char *const names[] = {
#define UDF(fn, id, shape, help, args) "ASTROOBS." #id,
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help, args) "ASTROOBS." #id,
#include "udf_u_list.h"
#undef UDFU
#define UDFM(fn, id, shape, help, args) "ASTROOBS." #id,
#include "udf_meta_list.h"
#undef UDFM
};
#define RT_U1 "QBB$"
#define RT_U2 "QBBBB$"
#define RT_U3 "QBBBBBB$"
#define RT_U4 "QBBBBBBBB$"
#define RT_U5 "QBBBBBBBBBB$"
#define RT_U6 "QBBBBBBBBBBBB$"
#define RT_U8 "QBBBBBBBBBBBBBBBB$"
#define RT_0 "Q$"
#define RT_1 "QB$"
#define RT_2 "QBB$"
#define RT_3 "QBBB$"
#define RT_4 "QBBBB$"
#define RT_5 "QBBBBB$"
#define RT_6 "QBBBBBB$"
#define RT_8 "QBBBBBBBB$"
#define RT_S2 RT_2
#define RT_S3 RT_3
#define RT_S4 RT_4
#define RT_L "QQQ$"
#define RT_T "QQ$"
#define RT_I "QQQB$"
#define RT_D "QQQBB$"
static const char *const types[] = {
#define UDF(fn, id, shape, help, args) RT_##shape,
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help, args) RT_U##shape,
#include "udf_u_list.h"
#undef UDFU
#define UDFM(fn, id, shape, help, args) RT_##shape,
#include "udf_meta_list.h"
#undef UDFM
};
static const char *const procedures[] = {
#define UDF(fn, id, shape, help, args) "xll_" #fn,
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help, args) "xll_" #fn "_u",
#include "udf_u_list.h"
#undef UDFU
#define UDFM(fn, id, shape, help, args) "xll_" #fn,
#include "udf_meta_list.h"
#undef UDFM
};
static unsigned registrations[sizeof(names) / sizeof(*names)];
static void check(int condition, const char *message) {
    if (!condition) { ++failures; fprintf(stderr, "FAIL: %s\n", message); }
}
static int text_equal(const XLOPER12 *value, const char *text) {
    uint64_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        length != value->val.str[0]) { return 0; }
    for (uint64_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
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
        if (reject_coercion != 0) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count < 10 || args == NULL || result == NULL) { return 1; }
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
TEST_1(airmass_young_irvine, 0.5, 0, 0, -1)
TEST_1(airmass_hardie, 0.5, 0, 0, -1)
TEST_1(airmass_rozenberg, 0.5, 0, 0, -1)
TEST_1(airmass_kasten_young, 0.5, 0, 0, -1)
TEST_1(airmass_young, 0.5, 0, 0, -1)
TEST_1(airmass_pickering, 0.5, 0, 0, -1)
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
/* The gate compiles these test fragments as one harness translation unit. */
#include "replay.h"
#include "docs.h"
#include "uncertain.h"
static void test_arrays(HMODULE module) {
    typedef XLOPER12 *(__stdcall *Total)(XLOPER12 *);
    typedef XLOPER12 *(__stdcall *Fit)(XLOPER12 *, XLOPER12 *);
    Total total = NULL; Fit fit = NULL; FARPROC address = symbol(module, "xll_magnitude_total");
    memcpy((void *)&total, (const void *)&address, sizeof(total));
    address = symbol(module, "xll_langley_fit"); memcpy((void *)&fit, (const void *)&address, sizeof(fit));
    if (total == NULL || fit == NULL) { return; }
    const double data[] = {1, 2, 3, 4}; XLOPER12 cells[4];
    XLOPER12 array = input_array(cells, data, 4); array.val.array.rows = 2; array.val.array.columns = 2;
    cells[1].xltype = xltypeInt; cells[1].val.integer = 2;
    double expected = 0; check(rm_astroobs_magnitude_total(data, 4, &expected, NULL) == 0, "matrix C success");
    const XLOPER12 *got = total(&array);
    check(same_result(got, &expected, 1, 0), "row-major matrix with integer cell");
    XLOPER12 text_cells[4]; memcpy(text_cells, cells, sizeof(cells)); text_cells[1].xltype = xltypeStr;
    XLOPER12 invalid = array; invalid.val.array.lparray = text_cells; got = total(&invalid);
    check(got->xltype == xltypeErr && got->val.err == xlerrValue, "text cell VALUE");
    XLOPER12 other = array; other.val.array.rows = 1; got = fit(&array, &other);
    check(got->xltype == xltypeErr && got->val.err == xlerrNum, "unequal Langley lengths NUM");
    array.val.array.rows = 0; got = total(&array);
    check(got->xltype == xltypeErr && got->val.err == xlerrNum, "empty slice NUM");
    got = total(NULL); check(got->xltype == xltypeErr && got->val.err == xlerrValue, "null slice VALUE");
    reject_coercion = 1; got = total(&other); reject_coercion = 0;
    check(got->xltype == xltypeErr && got->val.err == xlerrValue, "coercion failure VALUE");
}
#include "metadata.h"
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
        test_airmass_young_irvine(module);
        test_airmass_hardie(module);
        test_airmass_rozenberg(module);
        test_airmass_kasten_young(module);
        test_airmass_young(module);
        test_airmass_pickering(module);
        test_observed_magnitude(module);
        test_manager(module);
        test_metadata(module);
        test_key_info(module);
        coverage(); replay(module, argv[2]); spectrum_replay(module, "tests/data/spectrum.tsv"); dust_spectrum_invalid(module); test_arrays(module); test_docs(module);
        test_uncertain(module, "tests/data/uncertain_reference.tsv");
        reject_registration = 1; check(open() == 0, "registration error rejected");
        check(close() == 1, "xlAutoClose");
    }
    check(FreeLibrary(module) != 0, "FreeLibrary");
    printf("XLL: %u registrations, C-bit checks for every UDF, 4 invalid inputs; %u failures\n",
           (unsigned)(sizeof(names) / sizeof(*names)), failures);
    return failures == 0 ? 0 : 1;
}
