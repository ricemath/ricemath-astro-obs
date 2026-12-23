/*
 * Optional C ABI of measured inputs and outputs with an uncertainty note.
 * Include this header in addition to the plain header; it includes the plain header, which
 * stays unchanged. Plain callers never need this header.
 *
 * Layouts (frozen). Measured input: value, then std_dev, same unit as value. Measured output:
 * value, std_dev, then the int32_t note. The _f32 types use float for value and std_dev.
 *   rm_measured          { double value; double std_dev; }                 16 bytes
 *   rm_measured_out      { double value; double std_dev; int32_t note; }   24 bytes
 *   rm_measured_f32      { float value; float std_dev; }                    8 bytes
 *   rm_measured_out_f32  { float value; float std_dev; int32_t note; }     12 bytes
 *
 * The types have shared guards, so a header of another library that defines the same types
 * with the same guards can be included in either order.
 *
 * Note: 0 means no report. Otherwise note is kind + 256 * (input position + 1), where kind 1
 * is near_limit and kind 2 is unavailable, and the input position is zero-based among the
 * measured inputs. The caller is responsible for inspecting note after each call: a status
 * code of 0 can come with a nonzero note. rm_astro_obs_note_text returns static text that
 * must not be freed.
 */
#ifndef RICEMATH_ASTRO_OBS_UNCERTAIN_H
#define RICEMATH_ASTRO_OBS_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_astroobs.h"
#ifdef __cplusplus
extern "C" {
#endif

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct rm_measured {
    double value;
    double std_dev;
} rm_measured;
#endif

#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct rm_measured_out {
    double value;
    double std_dev;
    int32_t note;
} rm_measured_out;
#endif

#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct rm_measured_f32 {
    float value;
    float std_dev;
} rm_measured_f32;
#endif

#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct rm_measured_out_f32 {
    float value;
    float std_dev;
    int32_t note;
} rm_measured_out_f32;
#endif

#define RM_ASTRO_OBS_NOTE_NONE INT32_C(0)
#define RM_ASTRO_OBS_NOTE_NEAR_LIMIT INT32_C(1)
#define RM_ASTRO_OBS_NOTE_UNAVAILABLE INT32_C(2)

/* Static text of the kind of a note: "no report", "near_limit", "unavailable" or "unknown". */
const char *rm_astro_obs_note_text(int32_t note);

/* Lower-level _propagate calls. value and std_dev hold the inputs in the plain order; corr is a
 * row-major n by n matrix or NULL (independent). out_grad may be NULL; it receives the n partial
 * derivatives. Outputs are written only when the return value is 0. */
int32_t rm_astroobs_airmass_plane_parallel_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_spherical_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_exponential_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_observed_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extra_atmospheric_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_transmission_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extinction_from_optical_depth_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_from_extinction_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_power_law_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angstrom_exponent_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_rayleigh_optical_depth_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ab_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_ab_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_st_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_st_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_nu_from_lambda_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_lambda_from_nu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_hour_angle_at_zenith_distance_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_rate_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_rate_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_from_flux_ratio_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_ratio_from_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_sum_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_modulus_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_from_modulus_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_absolute_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_per_pixel_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_count_rate_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_surface_brightness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_apparent_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_error_from_snr_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_column_from_dobson_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_optical_depth_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_extinction_magnitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_plate_scale_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angular_size_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_size_from_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_offset_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_diffraction_limit_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_apparent_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_differential_refraction_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_tan_series_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_apparent_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_dawes_limit_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_fried_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_power_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_ccd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_ccd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_ccd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);

#ifdef __cplusplus
}
#endif
#endif
