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
