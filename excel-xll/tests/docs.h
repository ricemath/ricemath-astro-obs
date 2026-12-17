/* Included by harness.c so the unchanged gate builds and lints the document check. */
#ifndef XLL_TEST_SOURCE
/* A standalone compile of this file: on Windows targets, compile the one harness translation unit,
   which includes this file again with XLL_TEST_SOURCE defined. Other hosts have no windows.h, so
   the unit holds only one typedef there (ISO C forbids an empty translation unit). */
#ifdef _WIN32
#include "harness.c"
#else
typedef int xll_docs_test_needs_windows;
#endif
#else
static void example_number(HMODULE module, const char *name, const double *args,
                           size_t count, char output[256]) {
    const XLOPER12 *value = invoke(module, name, args, count);
    check(value != NULL && value->xltype == xltypeNum, "document example number");
    if (value != NULL && value->xltype == xltypeNum) {
        (void)snprintf(output, 256, "%s: %.12g", name, value->val.num);
    }
}
static void example_lines(HMODULE module, char output[4][256]) {
    const double airmass[] = {0.5, 758};
    const double flux[] = {3631};
    const double exposure[] = {10, 100, 5, 0.1, 3, 9};
    const double invalid[] = {-1};
    example_number(module, "airmass_spherical", airmass, 2, output[0]);
    example_number(module, "ab_magnitude", flux, 1, output[1]);
    example_number(module, "exposure_time", exposure, 6, output[2]);
    const XLOPER12 *value = invoke(module, "airmass_plane_parallel", invalid, 1);
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum,
          "document example NUM error");
    if (value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        (void)snprintf(output[3], 256, "airmass_plane_parallel: #NUM!");
    }
    for (size_t i = 0; i < 4; ++i) { puts(output[i]); }
}
static void compare_example(FILE *document, const char *const expected[4], unsigned *line_number) {
    char line[2048];
    for (size_t i = 0; i < 6; ++i) {
        ++*line_number;
        const char *want = "```text";
        if (i == 5) { want = "```"; }
        else if (i != 0) { want = expected[i - 1]; }
        const char *got = fgets(line, sizeof(line), document);
        if (got != NULL) { line[strcspn(line, "\r\n")] = '\0'; }
        if (got == NULL || strcmp(line, want) != 0) {
            fprintf(stderr, "XLL document line %u: expected [%s], found [%s]\n",
                    *line_number, want, got == NULL ? "<end of file>" : line);
            check(0, "document example differs");
            return;
        }
    }
}
static void test_docs(HMODULE module) {
    char expected[4][256] = {{0}};
    example_lines(module, expected);
    const char *const lines[] = {expected[0], expected[1], expected[2], expected[3]};
    FILE *document = fopen("docs/excel-xll.md", "r");
    check(document != NULL, "open docs/excel-xll.md");
    if (document == NULL) { return; }
    unsigned found[sizeof(names) / sizeof(*names)] = {0};
    static const char *const required[] = {
        "not signed", "D55", "Unblock", "SmartScreen", "Owner steps", "Microsoft SDK"
    };
    unsigned present[sizeof(required) / sizeof(*required)] = {0};
    char line[2048]; unsigned line_number = 0; unsigned examples = 0;
    while (fgets(line, sizeof(line), document) != NULL) {
        ++line_number;
        check(strstr(line, "TODO") == NULL, "document has no TODO");
        for (size_t i = 0; i < sizeof(required) / sizeof(*required); ++i) {
            if (strstr(line, required[i]) != NULL) { present[i] = 1; }
        }
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            char entry[160]; (void)snprintf(entry, sizeof(entry), "| `%s` |", names[i]);
            if (strncmp(line, entry, strlen(entry)) == 0) { ++found[i]; }
        }
        line[strcspn(line, "\r\n")] = '\0';
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples; compare_example(document, lines, &line_number);
        }
    }
    check(!ferror(document), "read XLL document");
    check(fclose(document) == 0, "close XLL document");
    check(examples == 1, "one marked XLL example block");
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        check(found[i] == 1 && registrations[i] == 1, names[i]);
    }
    for (size_t i = 0; i < sizeof(required) / sizeof(*required); ++i) {
        check(present[i] != 0, required[i]);
    }
}
#endif
