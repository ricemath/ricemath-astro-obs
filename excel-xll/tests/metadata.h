/* Given the loaded add-in, metadata calls return the linked C library's values. */
#include "ricemath_astroobs_settings.h"
static void test_metadata(HMODULE module) {
    typedef XLOPER12 *(__stdcall *Metadata)(void);
    const char *const symbols[] = {"xll_version", "xll_settings_align", "xll_settings_key_count"};
    for (size_t i = 0; i < sizeof(symbols) / sizeof(*symbols); ++i) {
        Metadata call = NULL;
        FARPROC address = symbol(module, symbols[i]);
        memcpy((void *)&call, (const void *)&address, sizeof(call));
        if (call == NULL) { continue; }
        const XLOPER12 *got = call();
        if (i == 0) {
            check(text_equal(got, rm_astroobs_version()), "version text agrees with C");
        } else {
            size_t expected = i == 1 ? rm_astroobs_settings_align() : rm_astroobs_settings_key_count();
            check(got->xltype == xltypeNum && got->val.num == (double)expected, "metadata number agrees with C");
        }
    }
}

/* Given each valid schema index, the spilled record preserves every C field. */
static void test_key_info(HMODULE module) {
    typedef XLOPER12 *(__stdcall *Info)(double);
    Info call = NULL;
    FARPROC address = symbol(module, "xll_settings_info");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { return; }
    size_t count = rm_astroobs_settings_key_count();
    for (size_t i = 0; i < count; ++i) {
        rm_astroobs_key_info expected = {0};
        check(rm_astroobs_settings_info(i, &expected, NULL) == 0, "C schema key");
        const XLOPER12 *got = call((double)i);
        check(got->xltype == xltypeMulti && got->val.array.rows == 1 &&
              got->val.array.columns == 10, "schema row shape");
        if (got->xltype != xltypeMulti) { continue; }
        const XLOPER12 *cells = got->val.array.lparray;
        const double numbers[] = {(double)expected.kind, expected.default_value, expected.min, expected.max};
        const char *const strings[] = {expected.key, expected.default_name, expected.unit,
                                      expected.citation, expected.locator, expected.text};
        for (size_t j = 0; j < 4; ++j) {
            check(cells[j].xltype == xltypeNum && bits(cells[j].val.num) == bits(numbers[j]), "schema numeric bits");
        }
        for (size_t j = 0; j < 6; ++j) { check(text_equal(&cells[j + 4], strings[j]), "schema text"); }
    }
    const double invalid[] = {-1, 0.5, (double)count, NAN, INFINITY, 2147483648.0};
    for (size_t i = 0; i < sizeof(invalid) / sizeof(*invalid); ++i) {
        const XLOPER12 *got = call(invalid[i]);
        check(got->xltype == xltypeErr && got->val.err == xlerrNum, "schema invalid index gives NUM");
    }
    check(call(0)->xltype == xltypeMulti, "schema call recovers after errors");
}
