/* Included by harness.c: the _U functions against tests/data/uncertain_reference.tsv. */
#include <math.h>
static const char *const u_names[] = {
#define UDFU(fn, id, shape, help, args) #fn,
#include "udf_u_list.h"
#undef UDFU
};
static const int u_arity[] = {
#define UDFU(fn, id, shape, help, args) shape,
#include "udf_u_list.h"
#undef UDFU
};
typedef XLOPER12 *(__stdcall *Call1)(double);
typedef XLOPER12 *(__stdcall *Call2)(double, double);
typedef XLOPER12 *(__stdcall *Call3)(double, double, double);
typedef XLOPER12 *(__stdcall *Call4)(double, double, double, double);
typedef XLOPER12 *(__stdcall *Call5)(double, double, double, double, double);
typedef XLOPER12 *(__stdcall *Call6)(double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *Call8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU1)(double, double);
typedef XLOPER12 *(__stdcall *CallU2)(double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU3)(double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU5)(double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU6)(double, double, double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *CallU8)(double, double, double, double, double, double, double, double, double, double, double, double, double, double, double, double);
#define U_FN(type) type f = NULL; memcpy((void *)&f, (const void *)&address, sizeof(f))
/* Call xll_<name> (measured == 0) or xll_<name>_u (measured == 1) with n inputs. */
static const XLOPER12 *u_call(HMODULE module, const char *name, int n, const double *v, const double *sd, int measured) {
    char symbol_name[160];
    (void)snprintf(symbol_name, sizeof(symbol_name), measured ? "xll_%s_u" : "xll_%s", name);
    FARPROC address = symbol(module, symbol_name);
    if (address == NULL) { return NULL; }
    if (!measured) {
        switch (n) {
        case 1: { U_FN(Call1); return f(v[0]); }
        case 2: { U_FN(Call2); return f(v[0], v[1]); }
        case 3: { U_FN(Call3); return f(v[0], v[1], v[2]); }
        case 4: { U_FN(Call4); return f(v[0], v[1], v[2], v[3]); }
        case 5: { U_FN(Call5); return f(v[0], v[1], v[2], v[3], v[4]); }
        case 6: { U_FN(Call6); return f(v[0], v[1], v[2], v[3], v[4], v[5]); }
        default: { U_FN(Call8); return f(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]); }
        }
    }
    switch (n) {
    case 1: { U_FN(CallU1); return f(v[0], sd[0]); }
    case 2: { U_FN(CallU2); return f(v[0], v[1], sd[0], sd[1]); }
    case 3: { U_FN(CallU3); return f(v[0], v[1], v[2], sd[0], sd[1], sd[2]); }
    case 4: { U_FN(CallU4); return f(v[0], v[1], v[2], v[3], sd[0], sd[1], sd[2], sd[3]); }
    case 5: { U_FN(CallU5); return f(v[0], v[1], v[2], v[3], v[4], sd[0], sd[1], sd[2], sd[3], sd[4]); }
    case 6: { U_FN(CallU6); return f(v[0], v[1], v[2], v[3], v[4], v[5], sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]); }
    default: { U_FN(CallU8); return f(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], sd[0], sd[1], sd[2], sd[3], sd[4], sd[5], sd[6], sd[7]); }
    }
}
static int u_index(const char *name) {
    for (size_t i = 0; i < sizeof(u_names) / sizeof(*u_names); ++i) {
        if (strcmp(name, u_names[i]) == 0) { return (int)i; }
    }
    return -1;
}
/* Split a table line at tabs; returns the number of fields. */
static int u_fields(char *line, char **fields) {
    char *cursor = line;
    int found = 0;
    char *end = strpbrk(line, "\r\n");
    if (end != NULL) { *end = '\0'; }
    fields[found++] = cursor;
    while (found < 20 && (cursor = strchr(cursor, '\t')) != NULL) { *cursor++ = '\0'; fields[found++] = cursor; }
    return found;
}
/* The standard deviation of input i: 1e-6 (1 + |x|) for even inputs, 0 for odd ones. */
static double u_sd(int i, double x) {
    if (i % 2 != 0) { return 0; }
    return 1e-6 * (1 + (x < 0 ? -x : x));
}
/* Check one table row; returns 1 when the row was checked. */
static unsigned u_row(HMODULE module, char **fields, int index) {
    int n = u_arity[index]; double v[8] = {0}; double g[8] = {0}; double sd[8] = {0}; const double zero[8] = {0};
    double variance = 0;
    for (int i = 0; i < n; ++i) {
        v[i] = strtod(fields[2 + i], NULL); g[i] = strtod(fields[10 + i], NULL);
        sd[i] = u_sd(i, v[i]);
        variance += (g[i] * sd[i]) * (g[i] * sd[i]);
    }
    const XLOPER12 *plain = u_call(module, fields[0], n, v, NULL, 0);
    if (plain == NULL || plain->xltype != xltypeNum) { return 0; }
    double plain_value = plain->val.num;
    const XLOPER12 *got = u_call(module, fields[0], n, v, sd, 1);
    check(got != NULL && got->xltype == xltypeMulti && got->val.array.rows == 1 && got->val.array.columns == 3, "row of three cells");
    if (got == NULL || got->xltype != xltypeMulti) { return 0; }
    const XLOPER12 *cells = got->val.array.lparray;
    check(cells[0].xltype == xltypeNum && bits(cells[0].val.num) == bits(plain_value), "uncertain value has the plain bits");
    double want = variance > 0 ? sqrt(variance) : 0;
    double have = cells[1].val.num;
    double slack = 1e-8 * want + 1e-300;
    check(cells[1].xltype == xltypeNum && fabs(have - want) <= slack, "std_dev agrees with the reference gradient");
    got = u_call(module, fields[0], n, v, zero, 1);
    check(got->val.array.lparray[1].xltype == xltypeNum && got->val.array.lparray[1].val.num == 0 &&
          bits(got->val.array.lparray[0].val.num) == bits(plain_value), "exact inputs give std_dev 0");
    return 1;
}
/* A refused call and a call near the limit. */
static void u_edges(HMODULE module) {
    /* A refused call: a negative std_dev gives a number error with the reason in the note cell. */
    const double bad_v[8] = {0.5, 758, 0, 0, 0, 0, 0, 0}; const double bad_sd[8] = {-1, 0, 0, 0, 0, 0, 0, 0};
    const XLOPER12 *refused = u_call(module, "airmass_spherical", 2, bad_v, bad_sd, 1);
    check(refused != NULL && refused->xltype == xltypeMulti && refused->val.array.lparray[0].xltype == xltypeErr &&
          refused->val.array.lparray[0].val.err == xlerrNum && refused->val.array.lparray[2].xltype == xltypeStr &&
          refused->val.array.lparray[2].val.str[0] != 0, "negative std_dev is refused with a reason");
    /* Near the limit: the result is complete and the note cell holds the warning text. */
    const double edge_v[8] = {0, 758, 0, 0, 0, 0, 0, 0}; const double edge_sd[8] = {0.01, 0, 0, 0, 0, 0, 0, 0};
    const XLOPER12 *edge = u_call(module, "airmass_spherical", 2, edge_v, edge_sd, 1);
    check(edge != NULL && edge->xltype == xltypeMulti && edge->val.array.lparray[0].xltype == xltypeNum &&
          edge->val.array.lparray[2].val.str[0] > 9 && edge->val.array.lparray[2].val.str[1] == 'n', "near_limit note");
}
static void test_uncertain(HMODULE module, const char *path) {
    FILE *table = fopen(path, "r");
    check(table != NULL, "uncertain reference table");
    if (table == NULL) { return; }
    static char line[4096]; unsigned checked = 0;
    while (fgets(line, sizeof(line), table) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        char *fields[20] = {0};
        int found = u_fields(line, fields);
        int index = u_index(fields[0]);
        if (index >= 0 && found >= 18) { checked += u_row(module, fields, index); }
    }
    check(fclose(table) == 0, "close reference table");
    check(checked >= 25, "reference rows checked for the _U functions");
    u_edges(module);
}
