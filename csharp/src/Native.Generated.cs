// Native entry points of the C library, written from capi/include/ricemath_astroobs.h.

using System.Runtime.InteropServices;

namespace RiceMath.AstroObs;

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_plane_parallel")]
    internal static partial int rm_astroobs_airmass_plane_parallel(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_plane_parallel_f32")]
    internal static partial int rm_astroobs_airmass_plane_parallel_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_spherical")]
    internal static partial int rm_astroobs_airmass_spherical(double zenith, double radius_ratio, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_spherical_f32")]
    internal static partial int rm_astroobs_airmass_spherical_f32(float zenith, float radius_ratio, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_exponential")]
    internal static partial int rm_astroobs_airmass_exponential(double zenith, double radius_ratio, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_exponential_f32")]
    internal static partial int rm_astroobs_airmass_exponential_f32(float zenith, float radius_ratio, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_young_irvine")]
    internal static partial int rm_astroobs_airmass_young_irvine(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_young_irvine_f32")]
    internal static partial int rm_astroobs_airmass_young_irvine_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_hardie")]
    internal static partial int rm_astroobs_airmass_hardie(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_hardie_f32")]
    internal static partial int rm_astroobs_airmass_hardie_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_rozenberg")]
    internal static partial int rm_astroobs_airmass_rozenberg(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_rozenberg_f32")]
    internal static partial int rm_astroobs_airmass_rozenberg_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_kasten_young")]
    internal static partial int rm_astroobs_airmass_kasten_young(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_kasten_young_f32")]
    internal static partial int rm_astroobs_airmass_kasten_young_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_young")]
    internal static partial int rm_astroobs_airmass_young(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_young_f32")]
    internal static partial int rm_astroobs_airmass_young_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_pickering")]
    internal static partial int rm_astroobs_airmass_pickering(double zenith, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_airmass_pickering_f32")]
    internal static partial int rm_astroobs_airmass_pickering_f32(float zenith, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_from_apparent")]
    internal static partial int rm_astroobs_refraction_from_apparent(double apparent_zenith, double index, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_from_apparent_f32")]
    internal static partial int rm_astroobs_refraction_from_apparent_f32(float apparent_zenith, float index, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_from_true")]
    internal static partial int rm_astroobs_refraction_from_true(double true_zenith, double index, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_from_true_f32")]
    internal static partial int rm_astroobs_refraction_from_true_f32(float true_zenith, float index, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_differential_refraction")]
    internal static partial int rm_astroobs_differential_refraction(double true_zenith, double index_1, double index_2, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_differential_refraction_f32")]
    internal static partial int rm_astroobs_differential_refraction_f32(float true_zenith, float index_1, float index_2, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_tan_series")]
    internal static partial int rm_astroobs_refraction_tan_series(double apparent_zenith, double a, double b, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_tan_series_f32")]
    internal static partial int rm_astroobs_refraction_tan_series_f32(float apparent_zenith, float a, float b, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_zenith_distance")]
    internal static partial int rm_astroobs_zenith_distance(double hour_angle, double declination, double latitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_zenith_distance_f32")]
    internal static partial int rm_astroobs_zenith_distance_f32(float hour_angle, float declination, float latitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_parallactic_angle")]
    internal static partial int rm_astroobs_parallactic_angle(double hour_angle, double declination, double latitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_parallactic_angle_f32")]
    internal static partial int rm_astroobs_parallactic_angle_f32(float hour_angle, float declination, float latitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_hour_angle_at_zenith_distance")]
    internal static partial int rm_astroobs_hour_angle_at_zenith_distance(double zenith, double declination, double latitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_hour_angle_at_zenith_distance_f32")]
    internal static partial int rm_astroobs_hour_angle_at_zenith_distance_f32(float zenith, float declination, float latitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_observed_magnitude")]
    internal static partial int rm_astroobs_observed_magnitude(double magnitude, double coefficient, double airmass, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_observed_magnitude_f32")]
    internal static partial int rm_astroobs_observed_magnitude_f32(float magnitude, float coefficient, float airmass, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_extra_atmospheric_magnitude")]
    internal static partial int rm_astroobs_extra_atmospheric_magnitude(double magnitude, double coefficient, double airmass, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_extra_atmospheric_magnitude_f32")]
    internal static partial int rm_astroobs_extra_atmospheric_magnitude_f32(float magnitude, float coefficient, float airmass, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_transmission")]
    internal static partial int rm_astroobs_transmission(double optical_depth, double airmass, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_transmission_f32")]
    internal static partial int rm_astroobs_transmission_f32(float optical_depth, float airmass, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_extinction_from_optical_depth")]
    internal static partial int rm_astroobs_extinction_from_optical_depth(double optical_depth, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_extinction_from_optical_depth_f32")]
    internal static partial int rm_astroobs_extinction_from_optical_depth_f32(float optical_depth, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_optical_depth_from_extinction")]
    internal static partial int rm_astroobs_optical_depth_from_extinction(double coefficient, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_optical_depth_from_extinction_f32")]
    internal static partial int rm_astroobs_optical_depth_from_extinction_f32(float coefficient, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_from_flux_ratio")]
    internal static partial int rm_astroobs_magnitude_from_flux_ratio(double ratio, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_from_flux_ratio_f32")]
    internal static partial int rm_astroobs_magnitude_from_flux_ratio_f32(float ratio, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_ratio_from_magnitude")]
    internal static partial int rm_astroobs_flux_ratio_from_magnitude(double magnitude_difference, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_ratio_from_magnitude_f32")]
    internal static partial int rm_astroobs_flux_ratio_from_magnitude_f32(float magnitude_difference, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_sum")]
    internal static partial int rm_astroobs_magnitude_sum(double magnitude_1, double magnitude_2, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_sum_f32")]
    internal static partial int rm_astroobs_magnitude_sum_f32(float magnitude_1, float magnitude_2, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_distance_modulus")]
    internal static partial int rm_astroobs_distance_modulus(double distance_pc, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_distance_modulus_f32")]
    internal static partial int rm_astroobs_distance_modulus_f32(float distance_pc, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_distance_from_modulus")]
    internal static partial int rm_astroobs_distance_from_modulus(double modulus, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_distance_from_modulus_f32")]
    internal static partial int rm_astroobs_distance_from_modulus_f32(float modulus, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_absolute_magnitude")]
    internal static partial int rm_astroobs_absolute_magnitude(double magnitude, double distance_pc, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_absolute_magnitude_f32")]
    internal static partial int rm_astroobs_absolute_magnitude_f32(float magnitude, float distance_pc, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_per_pixel")]
    internal static partial int rm_astroobs_magnitude_per_pixel(double surface_brightness, double pixel_area, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_per_pixel_f32")]
    internal static partial int rm_astroobs_magnitude_per_pixel_f32(float surface_brightness, float pixel_area, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_count_rate")]
    internal static partial int rm_astroobs_count_rate(double magnitude, double zero_point, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_count_rate_f32")]
    internal static partial int rm_astroobs_count_rate_f32(float magnitude, float zero_point, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ab_magnitude")]
    internal static partial int rm_astroobs_ab_magnitude(double flux_density, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ab_magnitude_f32")]
    internal static partial int rm_astroobs_ab_magnitude_f32(float flux_density, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_ab")]
    internal static partial int rm_astroobs_flux_density_from_ab(double magnitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_ab_f32")]
    internal static partial int rm_astroobs_flux_density_from_ab_f32(float magnitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_st_magnitude")]
    internal static partial int rm_astroobs_st_magnitude(double flux_density, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_st_magnitude_f32")]
    internal static partial int rm_astroobs_st_magnitude_f32(float flux_density, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_st")]
    internal static partial int rm_astroobs_flux_density_from_st(double magnitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_st_f32")]
    internal static partial int rm_astroobs_flux_density_from_st_f32(float magnitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_nu_from_lambda")]
    internal static partial int rm_astroobs_flux_nu_from_lambda(double flux_density, double wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_nu_from_lambda_f32")]
    internal static partial int rm_astroobs_flux_nu_from_lambda_f32(float flux_density, float wavelength, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_lambda_from_nu")]
    internal static partial int rm_astroobs_flux_lambda_from_nu(double flux_density, double wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_lambda_from_nu_f32")]
    internal static partial int rm_astroobs_flux_lambda_from_nu_f32(float flux_density, float wavelength, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_plate_scale")]
    internal static partial int rm_astroobs_plate_scale(double focal_length, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_plate_scale_f32")]
    internal static partial int rm_astroobs_plate_scale_f32(float focal_length, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_angular_size")]
    internal static partial int rm_astroobs_angular_size(double size, double focal_length, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_angular_size_f32")]
    internal static partial int rm_astroobs_angular_size_f32(float size, float focal_length, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_size_from_angle")]
    internal static partial int rm_astroobs_size_from_angle(double angle, double focal_length, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_size_from_angle_f32")]
    internal static partial int rm_astroobs_size_from_angle_f32(float angle, float focal_length, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_focal_plane_angle")]
    internal static partial int rm_astroobs_focal_plane_angle(double offset, double focal_length, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_focal_plane_angle_f32")]
    internal static partial int rm_astroobs_focal_plane_angle_f32(float offset, float focal_length, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_focal_plane_offset")]
    internal static partial int rm_astroobs_focal_plane_offset(double angle, double focal_length, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_focal_plane_offset_f32")]
    internal static partial int rm_astroobs_focal_plane_offset_f32(float angle, float focal_length, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_diffraction_limit")]
    internal static partial int rm_astroobs_diffraction_limit(double wavelength, double aperture, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_diffraction_limit_f32")]
    internal static partial int rm_astroobs_diffraction_limit_f32(float wavelength, float aperture, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_dawes_limit")]
    internal static partial int rm_astroobs_dawes_limit(double aperture, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_dawes_limit_f32")]
    internal static partial int rm_astroobs_dawes_limit_f32(float aperture, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_fried")]
    internal static partial int rm_astroobs_seeing_fwhm_fried(double wavelength, double r0, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_fried_f32")]
    internal static partial int rm_astroobs_seeing_fwhm_fried_f32(float wavelength, float r0, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_power")]
    internal static partial int rm_astroobs_seeing_fwhm_power(double fwhm_ref, double wavelength, double reference_wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_power_f32")]
    internal static partial int rm_astroobs_seeing_fwhm_power_f32(float fwhm_ref, float wavelength, float reference_wavelength, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_signal_to_noise")]
    internal static partial int rm_astroobs_signal_to_noise(double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, double exposure, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_signal_to_noise_f32")]
    internal static partial int rm_astroobs_signal_to_noise_f32(float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, float exposure, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_exposure_time")]
    internal static partial int rm_astroobs_exposure_time(double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_exposure_time_f32")]
    internal static partial int rm_astroobs_exposure_time_f32(float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_limiting_source_rate")]
    internal static partial int rm_astroobs_limiting_source_rate(double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double pixels, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_limiting_source_rate_f32")]
    internal static partial int rm_astroobs_limiting_source_rate_f32(float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float pixels, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_langley_fit")]
    internal static partial int rm_astroobs_langley_fit(in double airmass, nuint airmass_len, in double magnitude, nuint magnitude_len, out NativeLineFit result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_langley_fit_f32")]
    internal static partial int rm_astroobs_langley_fit_f32(in float airmass, nuint airmass_len, in float magnitude, nuint magnitude_len, out NativeLineFitF32 result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_optical_depth_power_law")]
    internal static partial int rm_astroobs_optical_depth_power_law(double tau_ref, double wavelength, double wavelength_ref, double exponent, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_optical_depth_power_law_f32")]
    internal static partial int rm_astroobs_optical_depth_power_law_f32(float tau_ref, float wavelength, float wavelength_ref, float exponent, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_angstrom_exponent")]
    internal static partial int rm_astroobs_angstrom_exponent(double tau_1, double wavelength_1, double tau_2, double wavelength_2, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_angstrom_exponent_f32")]
    internal static partial int rm_astroobs_angstrom_exponent_f32(float tau_1, float wavelength_1, float tau_2, float wavelength_2, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_rayleigh_optical_depth")]
    internal static partial int rm_astroobs_rayleigh_optical_depth(double tau_ref, double wavelength, double wavelength_ref, double pressure, double pressure_ref, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_rayleigh_optical_depth_f32")]
    internal static partial int rm_astroobs_rayleigh_optical_depth_f32(float tau_ref, float wavelength, float wavelength_ref, float pressure, float pressure_ref, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_zenith_distance_rate")]
    internal static partial int rm_astroobs_zenith_distance_rate(double hour_angle, double declination, double latitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_zenith_distance_rate_f32")]
    internal static partial int rm_astroobs_zenith_distance_rate_f32(float hour_angle, float declination, float latitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_parallactic_angle_rate")]
    internal static partial int rm_astroobs_parallactic_angle_rate(double hour_angle, double declination, double latitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_parallactic_angle_rate_f32")]
    internal static partial int rm_astroobs_parallactic_angle_rate_f32(float hour_angle, float declination, float latitude, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_surface_brightness")]
    internal static partial int rm_astroobs_surface_brightness(double magnitude, double pixel_area, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_surface_brightness_f32")]
    internal static partial int rm_astroobs_surface_brightness_f32(float magnitude, float pixel_area, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_apparent_magnitude")]
    internal static partial int rm_astroobs_apparent_magnitude(double absolute, double distance_pc, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_apparent_magnitude_f32")]
    internal static partial int rm_astroobs_apparent_magnitude_f32(float absolute, float distance_pc, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_error_from_snr")]
    internal static partial int rm_astroobs_magnitude_error_from_snr(double snr, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_error_from_snr_f32")]
    internal static partial int rm_astroobs_magnitude_error_from_snr_f32(float snr, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_shell_from_apparent")]
    internal static partial int rm_astroobs_refraction_shell_from_apparent(double apparent_zenith, double index, double radius_ratio, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_shell_from_apparent_f32")]
    internal static partial int rm_astroobs_refraction_shell_from_apparent_f32(float apparent_zenith, float index, float radius_ratio, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_shell_from_true")]
    internal static partial int rm_astroobs_refraction_shell_from_true(double true_zenith, double index, double radius_ratio, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_refraction_shell_from_true_f32")]
    internal static partial int rm_astroobs_refraction_shell_from_true_f32(float true_zenith, float index, float radius_ratio, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_signal_to_noise_ccd")]
    internal static partial int rm_astroobs_signal_to_noise_ccd(double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double exposure, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_signal_to_noise_ccd_f32")]
    internal static partial int rm_astroobs_signal_to_noise_ccd_f32(float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float exposure, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_exposure_time_ccd")]
    internal static partial int rm_astroobs_exposure_time_ccd(double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_exposure_time_ccd_f32")]
    internal static partial int rm_astroobs_exposure_time_ccd_f32(float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_limiting_source_rate_ccd")]
    internal static partial int rm_astroobs_limiting_source_rate_ccd(double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_limiting_source_rate_ccd_f32")]
    internal static partial int rm_astroobs_limiting_source_rate_ccd_f32(float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_optical_depth_from_table")]
    internal static partial int rm_astroobs_ozone_optical_depth_from_table(in double wavelengths, nuint wavelengths_len, in double cross_sections, nuint cross_sections_len, double wavelength, double dobson, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_optical_depth_from_table_f32")]
    internal static partial int rm_astroobs_ozone_optical_depth_from_table_f32(in float wavelengths, nuint wavelengths_len, in float cross_sections, nuint cross_sections_len, float wavelength, float dobson, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_cross_section_interpolated")]
    internal static partial int rm_astroobs_ozone_cross_section_interpolated(in double wavelengths, nuint wavelengths_len, in double cross_sections, nuint cross_sections_len, double wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_cross_section_interpolated_f32")]
    internal static partial int rm_astroobs_ozone_cross_section_interpolated_f32(in float wavelengths, nuint wavelengths_len, in float cross_sections, nuint cross_sections_len, float wavelength, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_column_from_dobson")]
    internal static partial int rm_astroobs_ozone_column_from_dobson(double dobson, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_column_from_dobson_f32")]
    internal static partial int rm_astroobs_ozone_column_from_dobson_f32(float dobson, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_optical_depth")]
    internal static partial int rm_astroobs_ozone_optical_depth(double cross_section, double dobson, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_optical_depth_f32")]
    internal static partial int rm_astroobs_ozone_optical_depth_f32(float cross_section, float dobson, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_extinction_magnitude")]
    internal static partial int rm_astroobs_ozone_extinction_magnitude(double optical_depth, double airmass, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_ozone_extinction_magnitude_f32")]
    internal static partial int rm_astroobs_ozone_extinction_magnitude_f32(float optical_depth, float airmass, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_total")]
    internal static partial int rm_astroobs_magnitude_total(in double magnitudes, nuint magnitudes_len, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_magnitude_total_f32")]
    internal static partial int rm_astroobs_magnitude_total_f32(in float magnitudes, nuint magnitudes_len, out float result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_ratio")]
    internal static partial int rm_astroobs_dust_extinction_ratio(int curve, double wavelength_um, double r_v, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_coefficient")]
    internal static partial int rm_astroobs_dust_extinction_coefficient(int curve, double wavelength_um, double r_v, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_magnitude")]
    internal static partial int rm_astroobs_dust_extinction_magnitude(int curve, double wavelength_um, double r_v, double colour_excess, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_corrected_for_extinction")]
    internal static partial int rm_astroobs_flux_corrected_for_extinction(double flux, double extinction_magnitude, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_colour_excess_from_line_ratio")]
    internal static partial int rm_astroobs_colour_excess_from_line_ratio(double observed_ratio, double intrinsic_ratio, double k_numerator, double k_denominator, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_stellar_colour_excess")]
    internal static partial int rm_astroobs_stellar_colour_excess(double nebular_colour_excess, double stellar_to_nebular, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_air_refractivity")]
    internal static partial int rm_astroobs_air_refractivity(int set, double vacuum_wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_air_wavelength_from_vacuum")]
    internal static partial int rm_astroobs_air_wavelength_from_vacuum(int set, double vacuum_wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_vacuum_wavelength_from_air")]
    internal static partial int rm_astroobs_vacuum_wavelength_from_air(int set, double air_wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_velocity_from_redshift")]
    internal static partial int rm_astroobs_velocity_from_redshift(int convention, double redshift, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_redshift_from_velocity")]
    internal static partial int rm_astroobs_redshift_from_velocity(int convention, double velocity_km_s, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_velocity_from_wavelength")]
    internal static partial int rm_astroobs_velocity_from_wavelength(int convention, double wavelength, double rest_wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_line_width_km_s")]
    internal static partial int rm_astroobs_line_width_km_s(double width, double wavelength, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_line_width_intrinsic")]
    internal static partial int rm_astroobs_line_width_intrinsic(double observed_width, double instrumental_width, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_k_correction_power_law")]
    internal static partial int rm_astroobs_k_correction_power_law(double redshift, double spectral_index, out double result, ref ErrorDetail detail);
    [LibraryImport(Library, EntryPoint = "rm_astroobs_log10_nu_l_nu")]
    internal static partial int rm_astroobs_log10_nu_l_nu(double flux_density_jy, double wavelength, double luminosity_distance_pc, out double result, ref ErrorDetail detail);
}
