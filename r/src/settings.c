/* The settings record of the C library for R. The text is parsed by the C library only. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_astroobs_settings.h"
#include "ricemath_astro_obs_uncertain.h"

static SEXP outcome(int32_t status, const rm_astroobs_error_detail *d, SEXP value) {
    const char *names[] = {"status", "value", "field", "reason", "line"};
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 5));
    for (int i = 0; i < 5; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    Rf_setAttrib(out, R_NamesSymbol, nm);
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger((int)status));
    SET_VECTOR_ELT(out, 1, status == 0 ? value : R_NilValue);
    SET_VECTOR_ELT(out, 2, Rf_mkString(status == 0 ? "" : d->field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(status == 0 ? "" : d->reason));
    SET_VECTOR_ELT(out, 4, Rf_ScalarInteger((status != 0 && (d->set & RM_ASTROOBS_DETAIL_INDEX)) ? (int)d->index : NA_INTEGER));
    UNPROTECT(2);
    return out;
}

static const char *str_arg(SEXP x) {
    if (TYPEOF(x) != STRSXP || XLENGTH(x) != 1) Rf_error("a single string is needed");
    return CHAR(STRING_ELT(x, 0));
}

static uint8_t *block_arg(SEXP b) {
    if (TYPEOF(b) != RAWSXP || (size_t)XLENGTH(b) < rm_astroobs_settings_size()) Rf_error("not a settings block");
    return RAW(b);
}

SEXP rmr_settings_size(void) {
    return Rf_ScalarInteger((int)rm_astroobs_settings_size());
}

/* op: default, get, get_named, set, set_named, apply_yaml, apply_env_text, apply_env_var,
 * write_yaml, fingerprint, validate. */
SEXP rmr_settings(SEXP op, SEXP block, SEXP a, SEXP b) {
    const char *o = str_arg(op);
    rm_astroobs_error_detail d;
    memset(&d, 0, sizeof d);
    uint8_t *p = block_arg(block);
    int32_t st;
    if (!strcmp(o, "default")) {
        st = rm_astroobs_settings_default(p, &d);
        return outcome(st, &d, R_NilValue);
    } else if (!strcmp(o, "get")) {
        double v = 0;
        st = rm_astroobs_settings_get(p, str_arg(a), &v, &d);
        return outcome(st, &d, Rf_ScalarReal(v));
    } else if (!strcmp(o, "get_named")) {
        char buf[64];
        size_t n = 0;
        st = rm_astroobs_settings_get_named(p, str_arg(a), buf, sizeof buf - 1, &n, &d);
        buf[n < sizeof buf ? n : sizeof buf - 1] = 0;
        return outcome(st, &d, Rf_mkString(buf));
    } else if (!strcmp(o, "set")) {
        if (TYPEOF(b) != REALSXP || XLENGTH(b) != 1) Rf_error("a single number is needed");
        st = rm_astroobs_settings_set(p, str_arg(a), REAL(b)[0], &d);
        return outcome(st, &d, R_NilValue);
    } else if (!strcmp(o, "set_named")) {
        st = rm_astroobs_settings_set_named(p, str_arg(a), str_arg(b), &d);
        return outcome(st, &d, R_NilValue);
    } else if (!strcmp(o, "apply_yaml") || !strcmp(o, "apply_env_text")) {
        size_t n = 0;
        st = o[6] == 'y' ? rm_astroobs_settings_apply_yaml(p, str_arg(a), &n, &d)
                         : rm_astroobs_settings_apply_env_text(p, str_arg(a), &n, &d);
        return outcome(st, &d, Rf_ScalarInteger((int)n));
    } else if (!strcmp(o, "apply_env_var")) {
        int32_t hit = 0;
        st = rm_astroobs_settings_apply_env_var(p, str_arg(a), str_arg(b), &hit, &d);
        return outcome(st, &d, Rf_ScalarLogical(hit != 0));
    } else if (!strcmp(o, "write_yaml")) {
        size_t cap = 4096, n = 0;
        for (;;) {
            char *buf = R_alloc(cap, 1);
            st = rm_astroobs_settings_write_yaml(p, buf, cap, &n, &d);
            if (st == 0) { buf[n] = 0; return outcome(st, &d, Rf_mkString(buf)); }
            if (!(d.set & RM_ASTROOBS_DETAIL_EXPECTED) || d.expected <= cap) return outcome(st, &d, R_NilValue);
            cap = (size_t)d.expected;
            memset(&d, 0, sizeof d);
        }
    } else if (!strcmp(o, "fingerprint")) {
        uint64_t f = 0;
        char buf[24];
        st = rm_astroobs_settings_fingerprint(p, &f, &d);
        snprintf(buf, sizeof buf, "%016llx", (unsigned long long)f);
        return outcome(st, &d, Rf_mkString(buf));
    } else if (!strcmp(o, "validate")) {
        st = rm_astroobs_settings_validate(p, &d);
        return outcome(st, &d, R_NilValue);
    }
    Rf_error("unknown settings operation");
    return R_NilValue;
}

typedef void (*with_fn)(void);
typedef int32_t (*with1)(const uint8_t *, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with2)(const uint8_t *, double, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with3)(const uint8_t *, double, double, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with4)(const uint8_t *, double, double, double, double, double *, rm_astroobs_error_detail *);
typedef int32_t (*with5)(const uint8_t *, double, double, double, double, double, double *, rm_astroobs_error_detail *);

#define WITH(n) {#n, (with_fn)(void (*)(void))rm_astroobs_##n##_with}
static const struct { const char *name; with_fn fn; } WITHS[] = {
    WITH(ab_magnitude), WITH(flux_density_from_ab), WITH(st_magnitude), WITH(flux_density_from_st),
    WITH(air_refractivity), WITH(air_wavelength_from_vacuum), WITH(vacuum_wavelength_from_air),
    WITH(velocity_from_redshift), WITH(redshift_from_velocity), WITH(velocity_from_wavelength),
    WITH(dust_extinction_ratio), WITH(dust_extinction_coefficient), WITH(dust_extinction_magnitude),
    WITH(stellar_colour_excess), WITH(rayleigh_optical_depth), WITH(dawes_limit),
    WITH(seeing_fwhm_fried), WITH(seeing_fwhm_power),
};

/* name, settings block, list of numbers: calls the `_with` function of the C library. */
SEXP rmr_settings_with(SEXP name, SEXP block, SEXP args) {
    const char *nm = str_arg(name);
    const uint8_t *p = block_arg(block);
    R_xlen_t n = XLENGTH(args);
    double v[8], out = 0;
    if (TYPEOF(args) != VECSXP || n < 1 || n > 5) Rf_error("one to five numbers are needed");
    for (R_xlen_t i = 0; i < n; i++) {
        SEXP x = VECTOR_ELT(args, i);
        if (TYPEOF(x) != REALSXP || XLENGTH(x) != 1) Rf_error("each number argument must be one numeric value");
        v[i] = REAL(x)[0];
    }
    for (size_t k = 0; k < sizeof WITHS / sizeof WITHS[0]; k++) {
        if (strcmp(WITHS[k].name, nm)) continue;
        rm_astroobs_error_detail d;
        memset(&d, 0, sizeof d);
        int32_t st;
        switch (n) {
        case 1: st = ((with1)WITHS[k].fn)(p, v[0], &out, &d); break;
        case 2: st = ((with2)WITHS[k].fn)(p, v[0], v[1], &out, &d); break;
        case 3: st = ((with3)WITHS[k].fn)(p, v[0], v[1], v[2], &out, &d); break;
        case 4: st = ((with4)WITHS[k].fn)(p, v[0], v[1], v[2], v[3], &out, &d); break;
        default: st = ((with5)WITHS[k].fn)(p, v[0], v[1], v[2], v[3], v[4], &out, &d); break;
        }
        return outcome(st, &d, Rf_ScalarReal(out));
    }
    Rf_error("no settings form for this function");
    return R_NilValue;
}

/* Metadata strings are copied into R-owned values. */
SEXP rmr_metadata(SEXP op, SEXP index) {
    const char *o = str_arg(op);
    if (!strcmp(o, "version")) return Rf_mkString(rm_astroobs_version());
    if (!strcmp(o, "align")) return Rf_ScalarInteger((int)rm_astroobs_settings_align());
    if (!strcmp(o, "key_count")) return Rf_ScalarInteger((int)rm_astroobs_settings_key_count());
    if (strcmp(o, "info")) Rf_error("unknown metadata operation");
    if (TYPEOF(index) != INTSXP || XLENGTH(index) != 1 || INTEGER(index)[0] < 0)
        Rf_error("index must be one nonnegative integer");
    rm_astroobs_key_info info;
    rm_astroobs_error_detail d;
    memset(&info, 0, sizeof info);
    memset(&d, 0, sizeof d);
    int32_t st = rm_astroobs_settings_info((size_t)INTEGER(index)[0], &info, &d);
    const char *names[] = {"kind", "default_value", "min", "max", "key", "default_name",
                           "unit", "citation", "locator", "text"};
    SEXP value = PROTECT(Rf_allocVector(VECSXP, 10));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 10));
    for (int i = 0; i < 10; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    Rf_setAttrib(value, R_NamesSymbol, nm);
    SET_VECTOR_ELT(value, 0, Rf_ScalarInteger((int)info.kind));
    SET_VECTOR_ELT(value, 1, Rf_ScalarReal(info.default_value));
    SET_VECTOR_ELT(value, 2, Rf_ScalarReal(info.min));
    SET_VECTOR_ELT(value, 3, Rf_ScalarReal(info.max));
    const char *strings[] = {info.key, info.default_name, info.unit, info.citation, info.locator, info.text};
    for (int i = 0; i < 6; i++) SET_VECTOR_ELT(value, i + 4, Rf_mkString(strings[i]));
    SEXP out = outcome(st, &d, value);
    UNPROTECT(2);
    return out;
}

static double measured_arg(SEXP x) {
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != 1)
        Rf_error("value, std_dev and wavelength must each be one numeric value");
    return REAL(x)[0];
}

/* One measured input, with optional 1 by 1 correlation. The core includes settings variance. */
SEXP rmr_settings_uncertain(SEXP op, SEXP block, SEXP wavelength, SEXP value, SEXP dev, SEXP corr) {
    const char *o = str_arg(op);
    const uint8_t *p = block_arg(block);
    double v = measured_arg(value), s = measured_arg(dev), wave = 0;
    int dust = !strcmp(o, "dust_u") || !strcmp(o, "dust_propagate");
    int prop = !strcmp(o, "dust_propagate") || !strcmp(o, "stellar_propagate");
    if (!dust && strcmp(o, "stellar_u") && strcmp(o, "stellar_propagate"))
        Rf_error("unknown uncertainty operation");
    if (dust) wave = measured_arg(wavelength);
    const double *cm = NULL;
    if (corr != R_NilValue) {
        measured_arg(corr);
        cm = REAL(corr);
    }
    double ov = 0, os = 0, grad = 0;
    int32_t note = 0, st;
    rm_astroobs_error_detail d;
    memset(&d, 0, sizeof d);
    if (prop) {
        st = dust ? rm_astroobs_dust_extinction_magnitude_with_propagate(p, wave, &v, &s, cm,
                        &ov, &os, &note, &grad, &d)
                  : rm_astroobs_stellar_colour_excess_with_propagate(p, &v, &s, cm,
                        &ov, &os, &note, &grad, &d);
    } else {
        rm_measured input = {v, s};
        rm_measured_out result = {0};
        st = dust ? rm_astroobs_dust_extinction_magnitude_with_u(p, wave, input, &result, &d)
                  : rm_astroobs_stellar_colour_excess_with_u(p, input, &result, &d);
        ov = result.value;
        os = result.std_dev;
        note = result.note;
    }
    const char *names[] = {"value", "std_dev", "note", "grad"};
    int n = prop ? 4 : 3;
    SEXP result = PROTECT(Rf_allocVector(VECSXP, n));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    Rf_setAttrib(result, R_NamesSymbol, nm);
    SET_VECTOR_ELT(result, 0, Rf_ScalarReal(ov));
    SET_VECTOR_ELT(result, 1, Rf_ScalarReal(os));
    SET_VECTOR_ELT(result, 2, Rf_ScalarInteger((int)note));
    if (prop) SET_VECTOR_ELT(result, 3, Rf_ScalarReal(grad));
    SEXP out = outcome(st, &d, result);
    UNPROTECT(2);
    return out;
}
