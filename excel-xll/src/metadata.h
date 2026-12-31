/* Metadata needs no settings handle and owns only per-thread return cells. */
#include "ricemath_astroobs_settings.h"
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
