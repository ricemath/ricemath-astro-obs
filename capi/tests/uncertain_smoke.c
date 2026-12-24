/* C99 test of the optional measured header: reference replay, notes, errors and four threads. */
#include "ricemath_astroobs.h"
#include "ricemath_astro_obs_uncertain.h"

#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failed;
static void check(int ok, const char *what, int line)
{
    if (!ok) {
        (void) fprintf(stderr, "FAILED: %s (line %d)\n", what, line);
        failed = 1;
    }
}
#define CHECK(x) check((x) != 0, #x, __LINE__)
#define CLOSE(a, b, tol) (fabs((double) (a) - (double) (b)) <= (tol) * fabs((double) (b)) + 1e-12)

static int same_bits(double a, double b)
{
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static double num(const char *text)
{
    return strtod(text, NULL);
}

static rm_measured mk(double v, double s) { rm_measured m; m.value = v; m.std_dev = s; return m; }
static rm_measured_f32 mk32(float v, float s) { rm_measured_f32 m; m.value = v; m.std_dev = s; return m; }

#include "uncertain_table.h"

/* Split a tab separated line in place; return the number of fields found. */
static int split(char *line, char **field, int max)
{
    int n = 0;
    char *p = line;
    char *e = strpbrk(line, "\r\n");
    if (e != NULL) {
        *e = 0;
    }
    field[n++] = p;
    while (n < max && (p = strchr(p, '\t')) != NULL) {
        *p++ = 0;
        field[n++] = p;
    }
    return n;
}

/* Run one reference row through the plain call, both measured precisions and the lower-level form. */
static void replay_row(const struct call *c, char **field)
{
    double v[8];
    double g[8];
    double sd[8];
    double plain = 0;
    double ov = 0;
    double os = 0;
    double grad[8] = { 0 };
    int32_t code;
    int32_t code32 = 0;
    int i;
    rm_measured_out y;
    rm_measured_out_f32 y32;
    for (i = 0; i < c->n; ++i) {
        v[i] = num(field[2 + i]);
        g[i] = num(field[10 + i]);
        sd[i] = 0.01 * fabs(v[i]);   /* exact when the value is 0 */
    }
    code = c->run(v, sd, &plain, &y, &y32, &code32, &ov, &os, grad);
    if (code != 0) {
        CHECK(rm_astroobs_error_kind(code) != RM_ASTROOBS_PANIC);
        return;
    }
    CHECK(same_bits(y.value, plain));
    CHECK(code32 == 0);
    CHECK(fabs((double) y32.value - plain) <= 2e-3 * fabs(plain) + 1e-4);   /* f32 rounds the inputs */
    for (i = 0; i < c->n; ++i) {
        CHECK(CLOSE(grad[i], g[i], 1e-9));
    }
    CHECK(CLOSE(y.std_dev, os, 1e-9));
    CHECK(CLOSE(y32.std_dev, os, 1e-2) || os > 1e30);
}

/* Replay every reference row: plain bits, both precisions and the gradient of the lower-level form. */
static void replay(const char *path)
{
    char line[1024];
    char *field[18];
    unsigned rows = 0;
    FILE *f = fopen(path, "r");
    CHECK(f != NULL);
    if (f == NULL) {
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        size_t k;
        int found = 0;
        if (line[0] == '#' || split(line, field, 18) < 18) {
            continue;
        }
        for (k = 0; k < sizeof calls / sizeof calls[0] && !found; ++k) {
            found = strcmp(field[0], calls[k].name) == 0;
            if (found) {
                replay_row(&calls[k], field);
                ++rows;
            }
        }
        CHECK(found);
    }
    (void) fclose(f);
    CHECK(rows >= 80);
}

static void exact_and_limit(void)
{
    rm_measured_out y;
    /* exact inputs: zero deviation, no note */
    CHECK(rm_astroobs_airmass_spherical_u(mk(0.5, 0.0), mk(758.0, 0.0), &y, NULL) == 0);
    CHECK(y.std_dev == 0.0 && y.note == 0);
    /* a limit within two deviations: status 0 and near_limit */
    CHECK(rm_astroobs_airmass_spherical_u(mk(1.5707, 0.01), mk(758.0, 0.0), &y, NULL) == 0);
    CHECK((y.note & 255) == 1);
    CHECK(strcmp(rm_astro_obs_note_text(y.note), "near_limit") == 0);
}

static void bad_deviations(void)
{
    rm_measured_out y;
    rm_measured_out sentinel;
    rm_astroobs_error_detail d;
    double bad[3];
    int k;
    sentinel.value = 123.5;
    sentinel.std_dev = 456.5;
    sentinel.note = 789;
    bad[0] = -1.0;
    bad[1] = INFINITY;
    bad[2] = NAN;
    for (k = 0; k < 3; ++k) {
        int32_t code;
        y = sentinel;
        memset(&d, 0, sizeof d);
        code = rm_astroobs_airmass_spherical_u(mk(0.5, bad[k]), mk(758.0, 0.0), &y, &d);
        CHECK(rm_astroobs_error_kind(code) == RM_ASTROOBS_INVALID_INPUT);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(same_bits(y.value, sentinel.value) && same_bits(y.std_dev, sentinel.std_dev));
        CHECK(y.note == sentinel.note);
    }
}

static void semantics(void)
{
    rm_measured_out_f32 y32;
    int32_t code;
    exact_and_limit();
    bad_deviations();
    code = rm_astroobs_airmass_spherical_u(mk(0.5, 0.0), mk(758.0, 0.0), NULL, NULL);
    CHECK(rm_astroobs_error_kind(code) == RM_ASTROOBS_NULL_POINTER);
    y32.value = 1.5f;
    y32.std_dev = 2.5f;
    y32.note = 7;
    code = rm_astroobs_airmass_plane_parallel_f32_u(mk32(NAN, 0.0f), &y32, NULL);
    CHECK(code != 0 && y32.value == 1.5f && y32.std_dev == 2.5f && y32.note == 7);
}

static void *worker(void *arg)
{
    int i;
    rm_measured_out y;
    rm_measured_out_f32 y32;
    rm_astroobs_error_detail d;
    double first = 0;
    (void) arg;
    for (i = 0; i < 2000; ++i) {
        CHECK(rm_astroobs_airmass_spherical_u(mk(0.5, 0.01), mk(758.0, 0.5), &y, NULL) == 0);
        if (i == 0) { first = y.std_dev; }
        CHECK(y.std_dev == first);
        CHECK(rm_astroobs_airmass_spherical_f32_u(mk32(1.5707f, 0.01f), mk32(758.0f, 0.0f), &y32, NULL) == 0);
        CHECK((y32.note & 255) == 1);
        memset(&d, 0, sizeof d);
        CHECK(rm_astroobs_airmass_spherical_u(mk(0.5, -1.0), mk(758.0, 0.0), &y, &d) != 0);
        CHECK(strcmp(d.field, "std_dev") == 0);
    }
    return NULL;
}

int main(int argc, char **argv)
{
    pthread_t t[4];
    int i;
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    semantics();
    for (i = 0; i < 4; ++i) { CHECK(pthread_create(&t[i], NULL, worker, NULL) == 0); }
    for (i = 0; i < 4; ++i) { (void) pthread_join(t[i], NULL); }
    return failed;
}
