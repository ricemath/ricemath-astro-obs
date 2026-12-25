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

/* Measured calls. Each _u call takes rm_measured and each _f32_u call takes rm_measured_f32 for
 * every real input of the plain call, in the plain order, and writes one measured output. The
 * standard deviation has the unit of its value (a temperature deviation is a difference). The
 * error detail is last, as in the plain call; it may be NULL. A failed call returns the status
 * of the plain call (a bad std_dev is invalid input with the field std_dev) and leaves out
 * unchanged. A status of 0 can come with a nonzero out->note: read it after every call. */
int32_t rm_astroobs_airmass_plane_parallel_u(rm_measured zenith, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_plane_parallel_f32_u(rm_measured_f32 zenith, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_spherical_u(rm_measured zenith, rm_measured radius_ratio, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_spherical_f32_u(rm_measured_f32 zenith, rm_measured_f32 radius_ratio, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_exponential_u(rm_measured zenith, rm_measured radius_ratio, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_airmass_exponential_f32_u(rm_measured_f32 zenith, rm_measured_f32 radius_ratio, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_observed_magnitude_u(rm_measured magnitude, rm_measured coefficient, rm_measured airmass, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_observed_magnitude_f32_u(rm_measured_f32 magnitude, rm_measured_f32 coefficient, rm_measured_f32 airmass, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extra_atmospheric_magnitude_u(rm_measured magnitude, rm_measured coefficient, rm_measured airmass, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extra_atmospheric_magnitude_f32_u(rm_measured_f32 magnitude, rm_measured_f32 coefficient, rm_measured_f32 airmass, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_transmission_u(rm_measured optical_depth, rm_measured airmass, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_transmission_f32_u(rm_measured_f32 optical_depth, rm_measured_f32 airmass, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extinction_from_optical_depth_u(rm_measured optical_depth, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_extinction_from_optical_depth_f32_u(rm_measured_f32 optical_depth, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_from_extinction_u(rm_measured coefficient, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_from_extinction_f32_u(rm_measured_f32 coefficient, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_power_law_u(rm_measured tau_ref, rm_measured wavelength, rm_measured wavelength_ref, rm_measured exponent, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_optical_depth_power_law_f32_u(rm_measured_f32 tau_ref, rm_measured_f32 wavelength, rm_measured_f32 wavelength_ref, rm_measured_f32 exponent, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angstrom_exponent_u(rm_measured tau_1, rm_measured wavelength_1, rm_measured tau_2, rm_measured wavelength_2, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angstrom_exponent_f32_u(rm_measured_f32 tau_1, rm_measured_f32 wavelength_1, rm_measured_f32 tau_2, rm_measured_f32 wavelength_2, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_rayleigh_optical_depth_u(rm_measured tau_ref, rm_measured wavelength, rm_measured wavelength_ref, rm_measured pressure, rm_measured pressure_ref, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_rayleigh_optical_depth_f32_u(rm_measured_f32 tau_ref, rm_measured_f32 wavelength, rm_measured_f32 wavelength_ref, rm_measured_f32 pressure, rm_measured_f32 pressure_ref, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ab_magnitude_u(rm_measured flux_density, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ab_magnitude_f32_u(rm_measured_f32 flux_density, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_ab_u(rm_measured magnitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_ab_f32_u(rm_measured_f32 magnitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_st_magnitude_u(rm_measured flux_density, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_st_magnitude_f32_u(rm_measured_f32 flux_density, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_st_u(rm_measured magnitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_density_from_st_f32_u(rm_measured_f32 magnitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_nu_from_lambda_u(rm_measured flux_density, rm_measured wavelength, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_nu_from_lambda_f32_u(rm_measured_f32 flux_density, rm_measured_f32 wavelength, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_lambda_from_nu_u(rm_measured flux_density, rm_measured wavelength, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_lambda_from_nu_f32_u(rm_measured_f32 flux_density, rm_measured_f32 wavelength, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_hour_angle_at_zenith_distance_u(rm_measured zenith, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_hour_angle_at_zenith_distance_f32_u(rm_measured_f32 zenith, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_rate_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_zenith_distance_rate_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_rate_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_parallactic_angle_rate_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_from_flux_ratio_u(rm_measured ratio, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_from_flux_ratio_f32_u(rm_measured_f32 ratio, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_ratio_from_magnitude_u(rm_measured magnitude_difference, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_flux_ratio_from_magnitude_f32_u(rm_measured_f32 magnitude_difference, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_sum_u(rm_measured magnitude_1, rm_measured magnitude_2, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_sum_f32_u(rm_measured_f32 magnitude_1, rm_measured_f32 magnitude_2, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_modulus_u(rm_measured distance_pc, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_modulus_f32_u(rm_measured_f32 distance_pc, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_from_modulus_u(rm_measured modulus, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_distance_from_modulus_f32_u(rm_measured_f32 modulus, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_absolute_magnitude_u(rm_measured magnitude, rm_measured distance_pc, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_absolute_magnitude_f32_u(rm_measured_f32 magnitude, rm_measured_f32 distance_pc, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_per_pixel_u(rm_measured surface_brightness, rm_measured pixel_area, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_per_pixel_f32_u(rm_measured_f32 surface_brightness, rm_measured_f32 pixel_area, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_count_rate_u(rm_measured magnitude, rm_measured zero_point, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_count_rate_f32_u(rm_measured_f32 magnitude, rm_measured_f32 zero_point, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_surface_brightness_u(rm_measured magnitude, rm_measured pixel_area, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_surface_brightness_f32_u(rm_measured_f32 magnitude, rm_measured_f32 pixel_area, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_apparent_magnitude_u(rm_measured absolute, rm_measured distance_pc, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_apparent_magnitude_f32_u(rm_measured_f32 absolute, rm_measured_f32 distance_pc, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_error_from_snr_u(rm_measured snr, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_magnitude_error_from_snr_f32_u(rm_measured_f32 snr, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_column_from_dobson_u(rm_measured dobson, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_column_from_dobson_f32_u(rm_measured_f32 dobson, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_optical_depth_u(rm_measured cross_section, rm_measured dobson, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_optical_depth_f32_u(rm_measured_f32 cross_section, rm_measured_f32 dobson, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_extinction_magnitude_u(rm_measured optical_depth, rm_measured airmass, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_ozone_extinction_magnitude_f32_u(rm_measured_f32 optical_depth, rm_measured_f32 airmass, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_plate_scale_u(rm_measured focal_length, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_plate_scale_f32_u(rm_measured_f32 focal_length, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angular_size_u(rm_measured size, rm_measured focal_length, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_angular_size_f32_u(rm_measured_f32 size, rm_measured_f32 focal_length, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_size_from_angle_u(rm_measured angle, rm_measured focal_length, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_size_from_angle_f32_u(rm_measured_f32 angle, rm_measured_f32 focal_length, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_angle_u(rm_measured offset, rm_measured focal_length, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_angle_f32_u(rm_measured_f32 offset, rm_measured_f32 focal_length, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_offset_u(rm_measured angle, rm_measured focal_length, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_focal_plane_offset_f32_u(rm_measured_f32 angle, rm_measured_f32 focal_length, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_diffraction_limit_u(rm_measured wavelength, rm_measured aperture, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_diffraction_limit_f32_u(rm_measured_f32 wavelength, rm_measured_f32 aperture, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_apparent_u(rm_measured apparent_zenith, rm_measured index, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_apparent_f32_u(rm_measured_f32 apparent_zenith, rm_measured_f32 index, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_true_u(rm_measured true_zenith, rm_measured index, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_from_true_f32_u(rm_measured_f32 true_zenith, rm_measured_f32 index, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_differential_refraction_u(rm_measured true_zenith, rm_measured index_1, rm_measured index_2, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_differential_refraction_f32_u(rm_measured_f32 true_zenith, rm_measured_f32 index_1, rm_measured_f32 index_2, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_tan_series_u(rm_measured apparent_zenith, rm_measured a, rm_measured b, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_tan_series_f32_u(rm_measured_f32 apparent_zenith, rm_measured_f32 a, rm_measured_f32 b, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_apparent_u(rm_measured apparent_zenith, rm_measured index, rm_measured radius_ratio, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_apparent_f32_u(rm_measured_f32 apparent_zenith, rm_measured_f32 index, rm_measured_f32 radius_ratio, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_true_u(rm_measured true_zenith, rm_measured index, rm_measured radius_ratio, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_refraction_shell_from_true_f32_u(rm_measured_f32 true_zenith, rm_measured_f32 index, rm_measured_f32 radius_ratio, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_dawes_limit_u(rm_measured aperture, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_dawes_limit_f32_u(rm_measured_f32 aperture, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_fried_u(rm_measured wavelength, rm_measured r0, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_fried_f32_u(rm_measured_f32 wavelength, rm_measured_f32 r0, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_power_u(rm_measured fwhm_ref, rm_measured wavelength, rm_measured reference_wavelength, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_seeing_fwhm_power_f32_u(rm_measured_f32 fwhm_ref, rm_measured_f32 wavelength, rm_measured_f32 reference_wavelength, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_u(rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured exposure, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_f32_u(rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_f32 exposure, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_u(rm_measured snr, rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_f32_u(rm_measured_f32 snr, rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_u(rm_measured snr, rm_measured exposure, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_f32_u(rm_measured_f32 snr, rm_measured_f32 exposure, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_ccd_u(rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured exposure, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_signal_to_noise_ccd_f32_u(rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_f32 exposure, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_ccd_u(rm_measured snr, rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_exposure_time_ccd_f32_u(rm_measured_f32 snr, rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_ccd_u(rm_measured snr, rm_measured exposure, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_limiting_source_rate_ccd_f32_u(rm_measured_f32 snr, rm_measured_f32 exposure, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_out_f32 *out, rm_astroobs_error_detail *detail);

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

/* Functions that take the settings block (see ricemath_astroobs_settings.h). The block comes first.
 * There is no _f32 form: the plain _with functions work in double only. The standard deviation of
 * the constants in the block adds to the result. */
int32_t rm_astroobs_dust_extinction_magnitude_with_u(const uint8_t *settings, double wavelength_um, rm_measured colour_excess, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_stellar_colour_excess_with_u(const uint8_t *settings, rm_measured nebular_colour_excess, rm_measured_out *out, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_dust_extinction_magnitude_with_propagate(const uint8_t *settings, double wavelength_um, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);
int32_t rm_astroobs_stellar_colour_excess_with_propagate(const uint8_t *settings, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_astroobs_error_detail *detail);

#ifdef __cplusplus
}
#endif
#endif
