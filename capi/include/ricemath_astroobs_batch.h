#ifndef RICEMATH_ASTROOBS_BATCH_H
#define RICEMATH_ASTROOBS_BATCH_H
#include <stddef.h>
#include "ricemath_astroobs.h"
#ifdef __cplusplus
extern "C" {
#endif
/*
 * Batch calls: one plain function over n rows of a table. Each element has the bits of the plain
 * function. An element with an invalid input gets NaN; the call returns the code of the first such
 * element and sets RM_ASTROOBS_DETAIL_INDEX and index in detail. The out array does not overlap an
 * input. Status codes and the detail struct are those of ricemath_astroobs.h.
 */
int32_t rm_astroobs_airmass_plane_parallel_batch(const double *zenith, size_t n, double *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_observed_magnitude_batch(const double *magnitude, const double *coefficient, const double *airmass, size_t n, double *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_batch(const double *source_rate, const double *sky_rate, const double *dark_rate, const double *read_noise, const double *pixels, const double *exposure, size_t n, double *out, rm_astroobs_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
