/* C99 test of the optional measured header: reference replay, notes, errors and four threads. */
#include "ricemath_astroobs.h"
#include "ricemath_astro_obs_uncertain.h"

#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failed;
#define CHECK(x) do { if (!(x)) { (void) fprintf(stderr, "FAILED: %s (line %d)\n", #x, __LINE__); failed = 1; } } while (0)
#define CLOSE(a, b, tol) (fabs((double) (a) - (double) (b)) <= (tol) * fabs((double) (b)) + 1e-12)

static rm_measured mk(double v, double s) { rm_measured m; m.value = v; m.std_dev = s; return m; }
static rm_measured_f32 mk32(float v, float s) { rm_measured_f32 m; m.value = v; m.std_dev = s; return m; }

/* Replay the reference rows of the two airmass functions: plain bits, both precisions, gradients. */
static void replay(const char *path)
{
    char line[1024];
    unsigned rows = 0;
    FILE *f = fopen(path, "r");
    CHECK(f != NULL);
    if (f == NULL) return;
    while (fgets(line, sizeof line, f) != NULL) {
        char *field[18];
        int n = 0, i, ni, spherical, plane;
        char *p = line;
        double v[2], g[2], sd[2], plain, corr[4], ov, os, grad[2];
        int32_t note = -1, code;
        rm_measured_out y;
        rm_measured_out_f32 y32;
        if (line[0] == '#') continue;
        line[strcspn(line, "\r\n")] = 0;
        field[n++] = p;
        while (n < 18 && (p = strchr(p, '\t')) != NULL) { *p++ = 0; field[n++] = p; }
        if (n < 18) continue;
        spherical = strcmp(field[0], "airmass_spherical") == 0;
        plane = strcmp(field[0], "airmass_plane_parallel") == 0;
        if (!spherical && !plane) continue;
        ni = spherical ? 2 : 1;
        sd[0] = 0.01; sd[1] = 0.5;
        corr[0] = 1; corr[1] = 0; corr[2] = 0; corr[3] = 1;
        for (i = 0; i < ni; ++i) { v[i] = atof(field[2 + i]); g[i] = atof(field[10 + i]); }
        if (spherical) {
            CHECK(rm_astroobs_airmass_spherical(v[0], v[1], &plain, NULL) == 0);
            code = rm_astroobs_airmass_spherical_u(mk(v[0], sd[0]), mk(v[1], sd[1]), &y, NULL);
            CHECK(rm_astroobs_airmass_spherical_f32_u(mk32((float) v[0], (float) sd[0]),
                  mk32((float) v[1], (float) sd[1]), &y32, NULL) == 0);
            CHECK(rm_astroobs_airmass_spherical_propagate(v, sd, corr, &ov, &os, &note, grad, NULL) == 0);
        } else {
            CHECK(rm_astroobs_airmass_plane_parallel(v[0], &plain, NULL) == 0);
            code = rm_astroobs_airmass_plane_parallel_u(mk(v[0], sd[0]), &y, NULL);
            CHECK(rm_astroobs_airmass_plane_parallel_f32_u(mk32((float) v[0], (float) sd[0]), &y32, NULL) == 0);
            CHECK(rm_astroobs_airmass_plane_parallel_propagate(v, sd, corr, &ov, &os, &note, grad, NULL) == 0);
        }
        CHECK(code == 0);
        CHECK(memcmp(&y.value, &plain, sizeof plain) == 0);
        CHECK(CLOSE(y32.value, plain, 1e-5));
        for (i = 0; i < ni; ++i) CHECK(CLOSE(grad[i], g[i], 1e-9));
        CHECK(CLOSE(y.std_dev, os, 1e-9));
        CHECK(CLOSE(y32.std_dev, os, 1e-3));
        ++rows;
    }
    (void) fclose(f);
    CHECK(rows >= 7);
}

static void semantics(void)
{
    rm_measured_out y, sentinel;
    rm_astroobs_error_detail d;
    rm_measured_out_f32 y32;
    double bad[3];
    int32_t code;
    int k;
    sentinel.value = 123.5; sentinel.std_dev = 456.5; sentinel.note = 789;
    /* exact inputs: zero deviation, no note */
    CHECK(rm_astroobs_airmass_spherical_u(mk(0.5, 0.0), mk(758.0, 0.0), &y, NULL) == 0);
    CHECK(y.std_dev == 0.0 && y.note == 0);
    /* a limit within two deviations: status 0 and near_limit */
    CHECK(rm_astroobs_airmass_spherical_u(mk(1.5707, 0.01), mk(758.0, 0.0), &y, NULL) == 0);
    CHECK((y.note & 255) == 1);
    CHECK(strcmp(rm_astro_obs_note_text(y.note), "near_limit") == 0);
    /* bad deviations: the reason is named and the output is unchanged */
    bad[0] = -1.0; bad[1] = INFINITY; bad[2] = NAN;
    for (k = 0; k < 3; ++k) {
        y = sentinel;
        memset(&d, 0, sizeof d);
        code = rm_astroobs_airmass_spherical_u(mk(0.5, bad[k]), mk(758.0, 0.0), &y, &d);
        CHECK(rm_astroobs_error_kind(code) == RM_ASTROOBS_INVALID_INPUT);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(memcmp(&y, &sentinel, sizeof y) == 0);
    }
    code = rm_astroobs_airmass_spherical_u(mk(0.5, 0.0), mk(758.0, 0.0), NULL, NULL);
    CHECK(rm_astroobs_error_kind(code) == RM_ASTROOBS_NULL_POINTER);
    y32.value = 1.5f; y32.std_dev = 2.5f; y32.note = 7;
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
        if (i == 0) first = y.std_dev;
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
    for (i = 0; i < 4; ++i) CHECK(pthread_create(&t[i], NULL, worker, NULL) == 0);
    for (i = 0; i < 4; ++i) (void) pthread_join(t[i], NULL);
    return failed;
}
